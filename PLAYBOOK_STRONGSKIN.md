# StrongskinLabs - Splee Playbook (Final Launch Edition)

## Inventory, Margin & Timeline Rules (Read Before Unpausing)

* **Exact Batch 1 Stock (`ASIN: B0H3BSYM65`):** `993` units received at FBA (`HGR6`) minus `30` units in Amazon Vine = **`963` units remaining**.
  * **Paid Amazon Pool:** **`~923` units (~95.8%)** protected for paid Amazon US velocity (goal: ~780+ units sold to fund Batch 2).
  * **Hard MCF Seeding Cap:** **`40` jars max (~4.15%)**, released strictly in review-gated waves. Zero MCF wholesale on Batch 1.
* **Listing Readiness:** Both Amazon listing videos (`Amazon Product Overview v1.mp4` and `Product Operation & How-To v4.mp4`) are already approved (Dec 13). Wait for Prime badge (`~Dec 31`) + full 14-day warmup (`Jan 3`) before sending cold mail.
* **Coupon Stacking Guardrail (`$29.99` Retail / `$5.00` Launch Coupon Active):**
  * Amazon Coupons and Promo Codes **stack by default**. Never issue `15%-20%` promo codes while the `$5.00` coupon is active.
  * **Default (Creators & Gear Blogs):** Use the live **`$5.00` clippable launch coupon** (`$24.99` net) + **Amazon Attribution / Creator Connections (`10-15%` commission)** with **no extra promo code**.
  * **Club / Gym Group Code (only if needed):** Cap any custom promo code strictly at **`10%` (`-$3.00`)** so a stacked order never drops below **`$21.99` net** (`$8.00` max combined discount).
* **Execution Calendar & Wave Gates:**
  * **Dec 20 - Jan 3 (14-Day Warmup, Zero Cold Sends):** Do not send cold outreach over Christmas / New Year. Scrape, clean, and verify 100-150 US leads across the 4 segments in `SEGMENTS_US.md`.
  * **Jan 4 - Jan 10 (Wave 1A - Prime Live, 0+ Reviews):** Launch **Micro-Creators / Coaches (`7-8` jars)** + **Flagship Gym Head Setters (`3-5` jars)**. Ramp **`5/day` (Days 1-3) -> `10/day` (Days 4-7)** per sending mailbox.
  * **Jan 11 - Jan 20 (Wave 1B - Spring Semester Starts, 3-5+ Vine Reviews):** Launch **University Climbing Clubs (`4-6` jars)**. Ramp to **`15/day`** per sending mailbox. Ship MCF jars to Wave 1A positive replies.
  * **Late Jan (Wave 2 - Gate: `8-10+` Reviews at `>=4.3` Stars):** Launch **Niche Gear Blogs / Review Editors (`5-6` jars)** + allocate remaining **`15-18` jars** to whichever Wave 1 channel drove the most Attribution sales.
* **Pre-Launch Technical Checklist (Before Jan 4):**
  1. **Verify every scraped email (`<2%` bounce target):** Run all scraped lists (especially `.edu` university club emails, which turn over every school year) through an email verifier (connect a verifier key in Splee Project Settings or pre-verify CSVs) before approving drafts.
  2. **Turn OFF Open Tracking and Click Tracking** on every campaign so emails go out as pure `text/plain`.
  3. **Fix `UNSUBSCRIBE_URL` in `backend/.env`:** Because Splee runs locally (`PUBLIC_URL=http://localhost:3333`), Splee appends `http://localhost:3333/unsubscribe/<token>` to cold emails unless `UNSUBSCRIBE_URL` points to a public endpoint. Before Jan 4, deploy `deploy/unsubscribe-worker` (Cloudflare Worker on your secondary sending domain) and set `UNSUBSCRIBE_URL` in `backend/.env`.

---

## Paste-In Blocks for Splee Email Settings

### Sender name
```
Adrien
```

### Signature (Zero URLs - keep Email #1 100% link-free)
```
Adrien Hubert
Founder, StrongskinLabs
```

### Tone
```
friendly
```

### Max words
```
80
```

### CTA (call to action)
```
End with a soft, low-friction interest check asking if you can ship a 60 ml jar over on the house for them to test on their hands (e.g. "Mind if I send a 60 ml jar over for you to test on your hands?"). Never use the word "free", never include any links, and never ask for a call or meeting.
```

---

### Email instructions (main field - paste all of it)
```
WHO WE ARE
StrongskinLabs is an athlete-founded brand run by Adrien, a climber and street workout athlete. He makes StrongSkin Performance Balm: a 60 ml concentrated hand balm formulated with zero water for climbers, boulderers, calisthenics athletes, CrossFit athletes, and lifters.

PRODUCT FACTS (use only these, never invent others)
- 60 ml matte black jar, anhydrous formula made with zero water and zero filler
- 31% USP lanolin, 20% beeswax, 14% castor oil, 10.5% sunflower oil, 5% Dragon's Blood resin, 3% zinc oxide, 1.5% Centella asiatica
- Deeply white balm that melts immediately with finger warmth (one tiny half-pea micro-dose lasts months)
- Applied post-training on clean hands or before sleep (never right before gripping a bar or hold) so dry, rough calluses wake up conditioned, supple, and chalk-ready without a greasy film
- Origin: climbers were quietly using dog paw balm; Adrien engineered a cosmetic-grade version built specifically for human hands

THE OFFER (match to the recipient - never quote discount percentages above 10% in cold mail)
- Creators / coaches (Wave 1A): offer to ship a complimentary 60 ml jar on the house to test on their hands, with Amazon Creator Connections commission if they end up liking it.
- Independent climbing gyms / calisthenics studios (Wave 1A): offer to ship 1 complimentary 60 ml tester jar for their head setter or coaching crew to put through a week of sessions.
- University climbing clubs / local comps (Wave 1B): offer 1-2 complimentary 60 ml jars for club officers or comp podiums plus a member discount on Amazon for their team.
- Gear editors / bloggers (Wave 2): offer a complimentary 60 ml review jar shipped on the house, zero strings attached.
- Keep the ask effortless: a soft yes/no interest check ("Mind if I send a 60 ml jar over for you to test on your hands?"). Do not ask for their street address until they reply yes, or let them reply yes with a US address. No call, no meeting.

HOW TO WRITE
- Under 80 words. Pure plain text, short sentences, no bullet points, no bold, and never use long em-dashes.
- ZERO LINKS OR URLS in Email #1: do not include any http links, Amazon links, PDF links, or even naked domain names like strongskinlabs.com anywhere in the body or signature. Links are only shared after they reply.
- Open with one specific, true detail about THEM from research (their gym's setting or wall, their club's spring comp, a recent video, or the exact article they wrote). If research found nothing specific, skip the compliment and go straight to who Adrien is. Never invent compliments.
- Then one sentence on who Adrien is, one sentence on the zero-water balm, and the soft sample ask.
- Subject line: 3-6 words, casual lowercase feel, no brand name, no "x", and never the word "free". Good examples: "jar for your setting crew?", "hand balm for your climbers", "sample jar for your review?", "for your spring climbing comp".

WHO TO PITCH
- Pitch the person who tests gear or runs training/events: creator, coach, head setter, gym owner, club president, comp organizer, or gear editor.
- If the lead is a treasurer, board member, or admin role, do NOT pitch the product to them. Ask in one short line who handles gear or athlete partnerships for the group.

SPAM-FILTER WORDS TO NEVER USE
- Never write the word "free" anywhere in the subject or body (not even inside hyphenated words like "water-free", "risk-free", or "cost-free" because spam filters match "-free"). Say "zero water" or "anhydrous" instead of "water-free", and say "complimentary jar", "a 60 ml jar on me", or "on the house" instead of "free jar".
- Never write: "no cost", "no obligation", "no catch", "no risk", "100% guaranteed", "guarantee", "special promotion", "exclusive deal", "limited time", "act now", "buy now", "click here", "urgent", "winner".

COMPLIANCE RULES (Amazon and FTC - NEVER SAY)
- No medical or wound claims: never "heals", "healing", "cures", "treats", "damaged", "suffer", "repairs wounds", "prevents injury", "prevents blisters", "thickens skin", "clinically proven", "dermatologist approved". Use athletic recovery words: "recover", "recovery", "conditions", "raw", "peeling", "dry", "chalk-wrecked", "beat-up".
- Never say "science-backed", "long-lasting protection", "best", "#1", or "revolutionary".
- Never use long em-dashes. Use hyphens, commas, colons, or periods.
- Never ask for a call, demo, or meeting.
```

---

## Follow-ups

Keep 2 follow-ups. Set the delays to **4 days** and **7 days**. Zero links in follow-ups as well.

### Follow-up 1 instructions (day 4)
```
Two short sentences, under 35 words, in the same thread. Assume they missed it. Restate the offer to ship a 60 ml jar on me without any links, without long em-dashes, and without the words "free", "no cost", or "no obligation". Example feel: "Bumping this in case it got buried. Still happy to ship a 60 ml jar over on me if you want to test it after training."
```

### Follow-up 2 instructions (day 7, breakup)
```
One or two sentences, under 25 words, zero links. Polite close: say you won't follow up again and the jar offer stands whenever they want to try one. Never use the word "free" or long em-dashes.
```

---

## Auto-reply instructions (Links Allowed Here After They Reply)
Keep auto-reply mode on **approve** so you review every answer before it goes out.
```
If they say yes (without address): thank them warmly in two sentences and ask for their full US shipping address (name, street, city, state, ZIP) plus a phone number for Amazon MCF carrier tracking. You may include strongskinlabs.com/about here if helpful.
If they say yes with a US address: thank them, confirm the address back (ask for a phone number if missing for carrier tracking), say the jar ships out via MCF this week, and share the 3-point usage note: (1) zero-water formula, so use a tiny half-pea micro-dose, (2) massage for 15 seconds until matte, (3) apply strictly post-training or before sleep, never right before gripping.
If they ask where to buy, for a link, or about follower/member discounts: share your dedicated Amazon Attribution URL for ASIN B0H3BSYM65 and mention the $5 launch coupon on the page. For creators, offer Amazon Creator Connections (10-15% commission) with the $5 page coupon rather than stacking a big promo code. If a university club or gym needs a named group code, cap it strictly at 10% (never 15-20%, because promo codes stack with the $5 coupon).
If a gym asks about wholesale: say we are reserving Batch 2 pro-shop starter packs (12-24 jars, shipped carton-direct) for partner gyms and Adrien will follow up personally once their setters test the jar. Do not quote wholesale prices yet.
If a creator asks for an upfront flat fee: politely explain we are an independent athlete-run brand working through complimentary product, the $5 launch coupon for their audience, and Amazon Creator Connections commission rather than flat fees.
If they say no or ask to stop: thank them in one sentence and stop.
Never use the word "free" (or "-free"), never use long em-dashes, and never make medical claims.
```

---

## Example Email #1 (Wave 1A - Zero Links, Zero Spam Words)

> **Subject:** jar for your setting crew?
>
> Hi Marcus,
>
> Caught your recent comp set on the steep 45 wall at Crux. I'm Adrien, a climber who engineered an anhydrous hand balm with zero water (31% lanolin and 20% beeswax, melts with finger warmth, leaves beat-up calluses chalk-ready by morning).
>
> Mind if I send a 60 ml jar over on the house for you or your setters to test after a heavy setting day?
>
> Adrien Hubert
> Founder, StrongskinLabs
