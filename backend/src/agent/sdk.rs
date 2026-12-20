//! One Ollama call: a prompt in, a typed JSON answer out. In-process MCP tools and safe web tools
//! are exposed as Ollama function calls and turned into run events.

use std::collections::HashMap;
use std::sync::Arc;
use std::time::Duration;

use anyhow::{Context, anyhow};
use claude_agent_sdk_rs::{McpServerConfig, SdkMcpServer};
use serde::de::DeserializeOwned;
use serde_json::{Value, json};
use uuid::Uuid;

use super::{Ctx, ask, bluesky, channels, directory, discourse, hashnode, hiring, lemmy, linkedin, mastodon, nostr, places, reddit, stackexchange, threads, tumblr, x, youtube};
use crate::events;
use crate::state::AppState;

const WEB_SEARCH: &str = "WebSearch";
const WEB_FETCH: &str = "WebFetch";
const MAX_WEB_RESPONSE_BYTES: usize = 512 * 1024;
const MAX_WEB_TEXT_CHARS: usize = 12_000;

pub struct Call {
    pub system: String,
    pub prompt: String,
    pub schema: Value,
    pub web: bool,
    /// Offers the company database tool, leaving out the companies this project already has.
    pub directory: Option<Uuid>,
    /// Offers the company database's lookalikes tool too. Only for a project with customers to match.
    pub lookalikes: bool,
    /// Offers Google Maps search through the organization's key, as (organization, project). See places.rs.
    pub places: Option<(Uuid, Uuid)>,
    /// Offers the tool that lists a company's open roles from its job board.
    pub hiring: bool,
    pub max_turns: u32,
    /// Retained for agent callers; local Ollama inference does not apply or accrue an API budget.
    pub budget_usd: f64,
    pub timeout: Duration,
    /// In-process MCP servers by name, and the tools from them Ollama may use. When set they replace the X tools a
    /// research call gets otherwise.
    pub servers: HashMap<String, McpServerConfig>,
    pub server_tools: Vec<String>,
    /// AGENT_MODEL unless set.
    pub model: Option<String>,
}

impl Call {
    /// A task that searches and reads the web before answering.
    pub fn research(system: impl Into<String>, prompt: impl Into<String>, schema: Value, max_turns: u32) -> Self {
        Self {
            system: system.into(),
            prompt: prompt.into(),
            schema,
            web: true,
            directory: None,
            lookalikes: false,
            places: None,
            hiring: false,
            max_turns,
            budget_usd: 1.0,
            timeout: Duration::from_secs(6 * 60),
            servers: HashMap::new(),
            server_tools: vec![],
            model: None,
        }
    }

    /// A task that only reasons over the prompt: writing, classifying, answering.
    pub fn writing(system: impl Into<String>, prompt: impl Into<String>, schema: Value) -> Self {
        Self {
            system: system.into(),
            prompt: prompt.into(),
            schema,
            web: false,
            directory: None,
            lookalikes: false,
            places: None,
            hiring: false,
            max_turns: 4,
            budget_usd: 0.25,
            timeout: Duration::from_secs(2 * 60),
            servers: HashMap::new(),
            server_tools: vec![],
            model: None,
        }
    }
}

struct Attempt {
    output: Option<Value>,
    cost: f64,
    error: Option<String>,
}

/// Runs the call, retrying once when Ollama ends without a structured answer that parses as `T`.
/// With a run context, tool calls become events and the cost is added to the run.
pub async fn ask<T: DeserializeOwned>(state: &AppState, run: Option<&Ctx>, call: &Call) -> anyhow::Result<T> {
    let mut problem = String::new();
    for try_no in 0..2 {
        let prompt = if try_no == 0 {
            call.prompt.clone()
        } else {
            format!(
                "{}\n\nYour previous attempt ended without a valid answer ({problem}). Use at most 3 more tool calls, then return the answer.",
                call.prompt
            )
        };
        let attempt = once(state, run, call, prompt).await?;
        if let Some(ctx) = run {
            ctx.add_cost(attempt.cost).await;
        }
        match (attempt.output, attempt.error) {
            (Some(value), _) => match serde_json::from_value::<T>(value) {
                Ok(parsed) => return Ok(parsed),
                Err(e) => problem = format!("the answer did not match the schema: {e}"),
            },
            (None, Some(error)) => problem = error,
            (None, None) => problem = "no structured answer".into(),
        }
        tracing::warn!(try_no, %problem, "Ollama returned no usable answer");
    }
    Err(anyhow!("Ollama did not return a usable answer ({problem})"))
}

/// One attempt and no retry: the answer, if it parsed as `T`, and the call's cost (zero for local Ollama).
pub async fn ask_once<T: DeserializeOwned>(state: &AppState, call: &Call) -> anyhow::Result<(Option<T>, f64)> {
    let attempt = once(state, None, call, call.prompt.clone()).await?;
    let parsed = attempt.output.and_then(|value| serde_json::from_value(value).ok());
    if parsed.is_none() {
        tracing::warn!(error = ?attempt.error, "Ollama returned no usable answer");
    }
    Ok((parsed, attempt.cost))
}

async fn once(state: &AppState, run: Option<&Ctx>, call: &Call, mut prompt: String) -> anyhow::Result<Attempt> {
    let mut servers = call.servers.clone();
    let mut allowed = call.server_tools.clone();
    if let (true, true, Some(bird)) = (call.web, servers.is_empty(), &state.cfg.bird_bin) {
        servers.insert("x".to_string(), x::server(bird.clone(), None));
        allowed.extend([x::SEARCH.to_string(), x::READ.to_string()]);
        // In the task prompt, not the system prompt: the tasks' own step lists win over system guidance.
        prompt.push_str(x::GUIDANCE);
    }
    if let Some(project_id) = call.directory {
        servers.insert("directory".to_string(), directory::server(state.db.clone(), project_id, call.lookalikes));
        allowed.push(directory::SEARCH.to_string());
        prompt.push_str(directory::GUIDANCE);
        if call.lookalikes {
            allowed.push(directory::LOOKALIKES.to_string());
            prompt.push_str(directory::LOOKALIKE_GUIDANCE);
        }
    }
    if let Some((org_id, project_id)) = call.places {
        servers.insert("places".to_string(), places::server(state.clone(), org_id, project_id));
        allowed.push(places::SEARCH.to_string());
        prompt.push_str(places::GUIDANCE);
    }
    if call.hiring {
        servers.insert("hiring".to_string(), hiring::server(state.db.clone(), Arc::new(crate::jobs::Boards::new()?)));
        allowed.push(hiring::JOB_OPENINGS.to_string());
        prompt.push_str(hiring::GUIDANCE);
    }
    let (tools, handlers) = ollama_tools(call, &servers, &allowed).await?;
    let client = reqwest::Client::builder().timeout(call.timeout).build()?;
    let endpoint = format!("{}/api/chat", state.cfg.ollama_url.trim_end_matches('/'));
    let mut messages = vec![json!({"role": "system", "content": call.system}), json!({"role": "user", "content": prompt})];

    tokio::time::timeout(call.timeout, async {
        for _ in 0..call.max_turns.max(1) {
            let mut request = json!({
                "model": call.model.as_deref().unwrap_or(&state.cfg.agent_model),
                "messages": messages,
                "stream": false,
                "think": false,
                "options": {"temperature": 0}
            });
            if tools.is_empty() {
                // Only constrain output format when no tools are offered; combining `format` and `tools`
                // causes Ollama models (e.g. qwen3:8b) to skip tool calls and hallucinate JSON directly.
                request["format"] = call.schema.clone();
            } else {
                request["tools"] = json!(tools);
            }
            let response = client
                .post(&endpoint)
                .json(&request)
                .send()
                .await
                .context("could not connect to Ollama; make sure its local service is running")?
                .error_for_status()
                .context("Ollama returned an unsuccessful response")?
                .json::<Value>()
                .await
                .context("Ollama returned invalid JSON")?;
            let message = response.get("message").cloned().ok_or_else(|| anyhow!("Ollama response did not contain a message"))?;
            let tool_calls = message["tool_calls"].as_array().cloned().unwrap_or_default();
            if tool_calls.is_empty() {
                let content = message["content"].as_str().unwrap_or_default().to_string();
                if let Ok(parsed) = serde_json::from_str::<Value>(&content) {
                    return Ok(Attempt { output: Some(parsed), cost: 0.0, error: None });
                }
                if tools.is_empty() {
                    return Ok(Attempt {
                        output: None,
                        cost: 0.0,
                        error: (!content.trim().is_empty())
                            .then(|| format!("Ollama did not return valid JSON: {}", content.chars().take(240).collect::<String>())),
                    });
                }
                // Tool loop completed with prose; make one schema-constrained call (without tools) to extract JSON.
                messages.push(message);
                messages.push(json!({
                    "role": "user",
                    "content": "Return only a JSON object matching the requested schema based strictly on the tool results and answer above. Do not invent facts or omit required fields."
                }));
                let finalize_request = json!({
                    "model": call.model.as_deref().unwrap_or(&state.cfg.agent_model),
                    "messages": messages,
                    "stream": false,
                    "format": call.schema,
                    "think": false,
                    "options": {"temperature": 0}
                });
                let finalize_response = client
                    .post(&endpoint)
                    .json(&finalize_request)
                    .send()
                    .await
                    .context("could not connect to Ollama while formatting final JSON")?
                    .error_for_status()
                    .context("Ollama returned an unsuccessful response while formatting final JSON")?
                    .json::<Value>()
                    .await
                    .context("Ollama returned invalid JSON while formatting final JSON")?;
                let final_content = finalize_response["message"]["content"].as_str().unwrap_or_default();
                return Ok(Attempt {
                    output: serde_json::from_str(final_content).ok(),
                    cost: 0.0,
                    error: (!final_content.trim().is_empty())
                        .then(|| format!("Ollama did not return valid JSON: {}", final_content.chars().take(240).collect::<String>())),
                });
            }

            messages.push(message);
            for tool_call in tool_calls {
                let name = tool_call["function"]["name"]
                    .as_str()
                    .ok_or_else(|| anyhow!("Ollama returned a tool call without a name"))?;
                let input = tool_call["function"]["arguments"].clone();
                if let Some(ctx) = run {
                    report_tool(state, ctx, name, input.clone()).await;
                }
                let result = match name {
                    WEB_SEARCH => web_search(input["query"].as_str().unwrap_or_default())
                        .await
                        .unwrap_or_else(|e| format!("Tool error: {e}. Try a different search query.")),
                    WEB_FETCH => web_fetch(input["url"].as_str().unwrap_or_default())
                        .await
                        .unwrap_or_else(|e| format!("Tool error: {e}. Try a different URL or use WebSearch instead.")),
                    _ => call_mcp_tool(&handlers, name, input)
                        .await
                        .unwrap_or_else(|e| format!("Tool error: {e}")),
                };
                messages.push(json!({"role": "tool", "tool_name": name, "content": result}));
            }
        }
        Ok(Attempt {
            output: None,
            cost: 0.0,
            error: Some("Ollama reached the tool-call limit without returning a structured answer".into()),
        })
    })
    .await
    .map_err(|_| anyhow!("Ollama did not finish within {} minutes", call.timeout.as_secs().div_ceil(60)))?
}

struct McpToolTarget {
    server: Arc<dyn SdkMcpServer>,
    tool: String,
}

async fn ollama_tools(
    call: &Call,
    servers: &HashMap<String, McpServerConfig>,
    allowed: &[String],
) -> anyhow::Result<(Vec<Value>, HashMap<String, McpToolTarget>)> {
    let mut definitions = Vec::new();
    let mut handlers = HashMap::new();
    if call.web {
        definitions.extend([
            json!({"type": "function", "function": {"name": WEB_SEARCH, "description": "Search the public web for relevant pages.", "parameters": {
                "type": "object", "properties": {"query": {"type": "string"}}, "required": ["query"]
            }}}),
            json!({"type": "function", "function": {"name": WEB_FETCH, "description": "Read the text of a public web page.", "parameters": {
                "type": "object", "properties": {"url": {"type": "string"}}, "required": ["url"]
            }}}),
        ]);
    }
    for (server_name, config) in servers {
        let McpServerConfig::Sdk(server) = config else {
            anyhow::bail!("Ollama only supports in-process SDK MCP tools; unsupported server configuration: {server_name}");
        };
        let response = server.instance.handle_message(json!({"jsonrpc": "2.0", "id": 1, "method": "tools/list"})).await?;
        for tool in response["result"]["tools"].as_array().into_iter().flatten() {
            let tool_name = tool["name"].as_str().context("MCP tool has no name")?;
            let qualified_name = format!("mcp__{server_name}__{tool_name}");
            if !allowed.iter().any(|name| name == &qualified_name) {
                continue;
            }
            definitions.push(json!({"type": "function", "function": {
                "name": qualified_name,
                "description": tool["description"].as_str().unwrap_or_default(),
                "parameters": tool["inputSchema"].clone()
            }}));
            handlers.insert(
                qualified_name,
                McpToolTarget {
                    server: server.instance.clone(),
                    tool: tool_name.to_string(),
                },
            );
        }
    }
    Ok((definitions, handlers))
}

async fn call_mcp_tool(handlers: &HashMap<String, McpToolTarget>, name: &str, input: Value) -> anyhow::Result<String> {
    let target = handlers.get(name).with_context(|| format!("Ollama called an unavailable tool: {name}"))?;
    let response = target
        .server
        .handle_message(json!({"jsonrpc": "2.0", "id": 2, "method": "tools/call", "params": {"name": target.tool, "arguments": input}}))
        .await?;
    let result = &response["result"];
    let text = result["content"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|content| content["text"].as_str())
        .collect::<Vec<_>>()
        .join("\n");
    if result["isError"].as_bool().unwrap_or(false) {
        Ok(format!("Tool error: {text}"))
    } else {
        Ok(text)
    }
}

async fn web_search(query: &str) -> anyhow::Result<String> {
    anyhow::ensure!(!query.trim().is_empty(), "web search query cannot be empty");
    let mut url = reqwest::Url::parse("https://html.duckduckgo.com/html/")?;
    url.query_pairs_mut().append_pair("q", query.trim());
    let client = crate::hooks::public_client(&url).await?;
    let response = client
        .get(url)
        .header(reqwest::header::USER_AGENT, "Splee local research agent")
        .send()
        .await
        .context("web search request failed")?
        .error_for_status()
        .context("web search provider returned an unsuccessful response")?;
    let body = read_limited_body(response).await?;
    let html = String::from_utf8_lossy(&body);
    let results = search_results(&html);
    if results.is_empty() {
        Ok("No public web results were found for that query.".into())
    } else {
        Ok(results.join("\n"))
    }
}

async fn web_fetch(raw_url: &str) -> anyhow::Result<String> {
    let mut url = reqwest::Url::parse(raw_url)?;
    for redirect in 0..=4 {
        validate_web_url(&url)?;
        let client = crate::hooks::public_client(&url).await?;
        let response = client
            .get(url.clone())
            .header(reqwest::header::USER_AGENT, "Splee local research agent")
            .send()
            .await
            .context("web page request failed")?;
        if response.status().is_redirection() {
            anyhow::ensure!(redirect < 4, "web page redirected too many times");
            let location = response.headers().get(reqwest::header::LOCATION).context("web page redirect did not include a location")?;
            url = url.join(location.to_str()?)?;
            continue;
        }
        let response = response.error_for_status().context("web page returned an unsuccessful response")?;
        let body = read_limited_body(response).await?;
        let text = html_text(&String::from_utf8_lossy(&body));
        return Ok(format!("Page: {url}\n\n{}", text.chars().take(MAX_WEB_TEXT_CHARS).collect::<String>()));
    }
    anyhow::bail!("web page redirect handling ended unexpectedly")
}

fn validate_web_url(url: &reqwest::Url) -> anyhow::Result<()> {
    anyhow::ensure!(matches!(url.scheme(), "http" | "https"), "only public HTTP and HTTPS pages can be fetched");
    anyhow::ensure!(url.username().is_empty() && url.password().is_none(), "web page URLs cannot contain credentials");
    anyhow::ensure!(matches!(url.port_or_known_default(), Some(80 | 443)), "web pages must use the standard HTTP or HTTPS port");
    Ok(())
}

async fn read_limited_body(mut response: reqwest::Response) -> anyhow::Result<Vec<u8>> {
    let mut body = Vec::new();
    while let Some(chunk) = response.chunk().await? {
        anyhow::ensure!(body.len() + chunk.len() <= MAX_WEB_RESPONSE_BYTES, "web page exceeded the 512 KiB response limit");
        body.extend_from_slice(&chunk);
    }
    Ok(body)
}

fn search_results(html: &str) -> Vec<String> {
    let mut results = Vec::new();
    let mut remaining = html;
    while results.len() < 5 {
        let Some(start) = remaining.find("<a") else { break };
        remaining = &remaining[start..];
        let Some(tag_end) = remaining.find('>') else { break };
        let tag = &remaining[..=tag_end];
        let Some(class) = tag_attribute(tag, "class") else {
            remaining = &remaining[tag_end + 1..];
            continue;
        };
        if !class.split_ascii_whitespace().any(|class| class == "result__a") {
            remaining = &remaining[tag_end + 1..];
            continue;
        }
        let Some(href) = tag_attribute(tag, "href") else {
            remaining = &remaining[tag_end + 1..];
            continue;
        };
        let title_end = remaining[tag_end + 1..].find("</a>").map(|index| tag_end + 1 + index).unwrap_or(tag_end + 1);
        let title = html_text(&remaining[tag_end + 1..title_end]);
        let href = decode_html(&href);
        let target = reqwest::Url::parse(&href).or_else(|_| reqwest::Url::parse(&format!("https:{href}"))).ok().and_then(|url| {
            if url.host_str().is_some_and(|host| host.ends_with("duckduckgo.com")) && url.path() == "/l/" {
                url.query_pairs().find(|(key, _)| key == "uddg").map(|(_, value)| value.into_owned())
            } else {
                Some(url.to_string())
            }
        });
        if let Some(target) = target.filter(|target| reqwest::Url::parse(target).is_ok_and(|url| matches!(url.scheme(), "http" | "https"))) {
            results.push(format!("- {} — {}", if title.is_empty() { target.clone() } else { title }, target));
        }
        remaining = remaining.get(title_end.saturating_add(4)..).unwrap_or_default();
    }
    results
}

fn tag_attribute(tag: &str, name: &str) -> Option<String> {
    let mut remaining = tag.trim_start_matches('<').trim_end_matches('>').trim();
    remaining = remaining.split_once(char::is_whitespace).map_or("", |(_, attrs)| attrs);
    while !remaining.is_empty() {
        remaining = remaining.trim_start();
        let key_end = remaining.find(|ch: char| ch.is_whitespace() || ch == '=' || ch == '/').unwrap_or(remaining.len());
        if key_end == 0 {
            remaining = &remaining[1..];
            continue;
        }
        let key = &remaining[..key_end];
        remaining = remaining[key_end..].trim_start();
        if let Some(after_eq) = remaining.strip_prefix('=') {
            remaining = after_eq.trim_start();
            let (value, rest) = if let Some(rest) = remaining.strip_prefix('"') {
                rest.split_once('"').map(|(value, rest)| (value, rest))
            } else if let Some(rest) = remaining.strip_prefix('\'') {
                rest.split_once('\'').map(|(value, rest)| (value, rest))
            } else {
                let end = remaining.find(char::is_whitespace).unwrap_or(remaining.len());
                Some((&remaining[..end], &remaining[end..]))
            }?;
            if key.eq_ignore_ascii_case(name) {
                return Some(value.to_string());
            }
            remaining = rest;
        }
    }
    None
}

fn html_text(html: &str) -> String {
    let mut text = String::new();
    let mut tag = String::new();
    let mut in_tag = false;
    let mut skip = false;
    for ch in html.chars() {
        if in_tag {
            if ch == '>' {
                let name = tag.trim().trim_start_matches('/').split_ascii_whitespace().next().unwrap_or_default().to_ascii_lowercase();
                if matches!(name.as_str(), "script" | "style") {
                    skip = !tag.trim_start().starts_with('/');
                }
                if !skip && matches!(name.as_str(), "br" | "p" | "div" | "li" | "h1" | "h2" | "h3" | "tr") {
                    text.push('\n');
                }
                in_tag = false;
                tag.clear();
            } else {
                tag.push(ch);
            }
        } else if ch == '<' {
            in_tag = true;
            tag.clear();
        } else if !skip {
            text.push(ch);
        }
    }
    decode_html(&text).split_whitespace().collect::<Vec<_>>().join(" ")
}

fn decode_html(text: &str) -> String {
    text.replace("&amp;", "&")
        .replace("&quot;", "\"")
        .replace("&#39;", "'")
        .replace("&apos;", "'")
        .replace("&lt;", "<")
        .replace("&gt;", ">")
        .replace("&nbsp;", " ")
}

#[cfg(test)]
mod tests {
    use super::*;
    use claude_agent_sdk_rs::{McpToolResultContent, ToolResult, create_sdk_mcp_server, tool};

    #[test]
    fn search_results_extract_titles_and_unwrap_duckduckgo_redirects() {
        let html = r#"<a class="result__a" href="//duckduckgo.com/l/?uddg=https%3A%2F%2Fexample.com%2Fpage&amp;x=1">Example &amp; Company</a>"#;
        assert_eq!(search_results(html), ["- Example & Company — https://example.com/page"]);
    }

    #[test]
    fn page_text_omits_markup_and_embedded_scripts() {
        assert_eq!(html_text("<h1>Title</h1><script>hidden()</script><p>A &amp; B</p>"), "Title A & B");
    }

    #[test]
    fn public_page_urls_are_limited_to_standard_web_ports() {
        assert!(validate_web_url(&reqwest::Url::parse("https://example.com").unwrap()).is_ok());
        assert!(validate_web_url(&reqwest::Url::parse("http://example.com:11434").unwrap()).is_err());
        assert!(validate_web_url(&reqwest::Url::parse("https://user:pass@example.com").unwrap()).is_err());
    }

    #[tokio::test]
    async fn only_allowed_mcp_tools_are_exposed_and_invoked() {
        let lookup = tool!("lookup", "Read a value.", json!({"type": "object"}), |_args: Value| async {
            Ok(ToolResult {
                content: vec![McpToolResultContent::Text { text: "value".into() }],
                is_error: false,
            })
        });
        let server = McpServerConfig::Sdk(create_sdk_mcp_server("test", "1.0", vec![lookup]));
        let call = Call {
            server_tools: vec!["mcp__test__lookup".into()],
            ..Call::writing("", "", json!({"type": "object"}))
        };
        let (definitions, handlers) = ollama_tools(&call, &HashMap::from([("test".into(), server)]), &call.server_tools).await.unwrap();

        assert_eq!(definitions[0]["function"]["name"], "mcp__test__lookup");
        assert_eq!(call_mcp_tool(&handlers, "mcp__test__lookup", json!({})).await.unwrap(), "value");
        assert!(call_mcp_tool(&handlers, "mcp__test__hidden", json!({})).await.is_err());
    }
}

async fn report_tool(state: &AppState, ctx: &Ctx, name: &str, input: Value) {
    let line = match name {
        "WebSearch" => format!("searching \"{}\"…", input["query"].as_str().unwrap_or_default()),
        "WebFetch" => format!("fetching {}…", short_url(input["url"].as_str().unwrap_or_default())),
        x::SEARCH => format!("searching X \"{}\"…", input["query"].as_str().unwrap_or_default()),
        x::READ => format!("reading X post {}…", short_url(input["post"].as_str().unwrap_or_default())),
        directory::SEARCH => {
            let words = ["q", "category", "city", "country"]
                .iter()
                .filter_map(|k| input[*k].as_str())
                .filter(|s| !s.trim().is_empty());
            format!("searching the company database for \"{}\"…", words.collect::<Vec<_>>().join(" "))
        }
        directory::LOOKALIKES => "finding companies like your customers in the company database…".to_string(),
        places::SEARCH => format!(
            "searching Google Maps for \"{} in {}\"…",
            input["what"].as_str().unwrap_or_default(),
            input["where"].as_str().unwrap_or_default()
        ),
        hiring::JOB_OPENINGS => format!("checking open roles at {}…", input["domain"].as_str().unwrap_or_default()),
        reddit::SEARCH => match input["subreddit"].as_str().filter(|s| !s.is_empty()) {
            Some(sr) => format!("searching r/{sr} \"{}\"…", input["query"].as_str().unwrap_or_default()),
            None => format!("searching Reddit \"{}\"…", input["query"].as_str().unwrap_or_default()),
        },
        reddit::READ => format!("reading {}…", short_url(input["thread"].as_str().unwrap_or_default())),
        bluesky::SEARCH => format!("searching Bluesky \"{}\"…", input["query"].as_str().unwrap_or_default()),
        mastodon::SEARCH => format!("searching Mastodon \"{}\"…", input["query"].as_str().unwrap_or_default()),
        linkedin::SEARCH => format!("searching LinkedIn \"{}\"…", input["query"].as_str().unwrap_or_default()),
        linkedin::PEOPLE => match input["company"].as_str().filter(|c| !c.trim().is_empty()) {
            Some(company) => format!("searching LinkedIn for people at {}…", company.trim()),
            None => format!("searching LinkedIn for {}…", input["titles"].as_str().or(input["keywords"].as_str()).unwrap_or("people")),
        },
        linkedin::PROFILE => format!("reading {}…", short_url(input["profile"].as_str().unwrap_or_default())),
        threads::SEARCH => format!("searching Threads \"{}\"…", input["query"].as_str().unwrap_or_default()),
        youtube::SEARCH => format!("searching YouTube \"{}\"…", input["query"].as_str().unwrap_or_default()),
        bluesky::READ | mastodon::READ | linkedin::READ | threads::READ => format!("reading {}…", short_url(input["post"].as_str().unwrap_or_default())),
        youtube::READ => format!("reading {}…", short_url(input["video"].as_str().unwrap_or_default())),
        stackexchange::SEARCH => format!("searching Stack Exchange \"{}\"…", input["query"].as_str().unwrap_or_default()),
        stackexchange::READ => format!("reading {}…", short_url(input["question"].as_str().unwrap_or_default())),
        discourse::SEARCH => match input["forum"].as_str().filter(|f| !f.trim().is_empty()) {
            Some(forum) => format!("searching {} \"{}\"…", short_url(forum), input["query"].as_str().unwrap_or_default()),
            None => format!("searching Discourse \"{}\"…", input["query"].as_str().unwrap_or_default()),
        },
        discourse::READ => format!("reading {}…", short_url(input["topic"].as_str().unwrap_or_default())),
        lemmy::SEARCH => format!("searching Lemmy \"{}\"…", input["query"].as_str().unwrap_or_default()),
        lemmy::READ => format!("reading {}…", short_url(input["link"].as_str().unwrap_or_default())),
        nostr::SEARCH => format!("searching Nostr \"{}\"…", input["query"].as_str().unwrap_or_default()),
        tumblr::SEARCH => format!("searching Tumblr #{}…", input["tag"].as_str().unwrap_or_default().trim_start_matches('#')),
        hashnode::SEARCH => format!("searching Hashnode #{}…", input["tag"].as_str().unwrap_or_default().trim_start_matches('#')),
        channels::DISCORD_SEARCH => format!("searching Discord \"{}\"…", input["keywords"].as_str().unwrap_or_default()),
        channels::TELEGRAM_SEARCH => format!("searching Telegram \"{}\"…", input["keywords"].as_str().unwrap_or_default()),
        nostr::READ | tumblr::READ | hashnode::READ | channels::DISCORD_READ | channels::TELEGRAM_READ => {
            format!("reading {}…", short_url(input["link"].as_str().unwrap_or_default()))
        }
        other if other.starts_with(ask::PREFIX) => ask::progress(other),
        other => format!("{other}…"),
    };
    let step = ctx.step();
    // `tool` carries the raw call for UIs that want it, `log` is the human line.
    let _ = events::emit(state, ctx.run.id, step, "tool", "", json!({"name": name, "input": input})).await;
    let _ = events::emit(state, ctx.run.id, step, "log", &line, json!({})).await;
}

fn short_url(url: &str) -> String {
    let rest = url.split("://").nth(1).unwrap_or(url);
    let rest = rest.strip_prefix("www.").unwrap_or(rest).trim_end_matches('/');
    if rest.chars().count() > 60 {
        format!("{}…", rest.chars().take(59).collect::<String>())
    } else {
        rest.to_string()
    }
}
