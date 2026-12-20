# US Segments for Splee (Wave-Sequenced for Batch 1 Launch)

Create these 4 US segments in **Splee -> Segments -> Add Segment** during the **Dec 20 - Jan 3** warmup window.
Scrape, clean, and **verify every email (`<2%` bounce target)** before unpausing each wave.

---

## Wave 1A (Launch Mon, Jan 4, 2027 | Prime Live, 0+ Reviews)

### Segment 1: Climbing & Calisthenics Micro-Creators / Coaches (US)
* **MCF Allocation:** `7-8` jars (Wave 1A)
* **Discount Structure:** Live `$5.00` Amazon coupon + Amazon Attribution / Creator Connections (`10-15%` commission) - **no stacking promo code**

| Field | Value |
|-------|-------|
| Name | `Wave 1A - Creators & Coaches (US)` |
| Icon | `users` |
| Language | `lead` |
| Country | `US` |

**Targeting:**
```json
{
  "industries": ["fitness", "sports", "media", "content creation"],
  "keywords": ["climbing coach", "bouldering", "calisthenics coach", "street workout", "grip strength", "route setter"],
  "roles": ["coach", "creator", "founder", "trainer", "youtuber", "athlete"],
  "countries": ["US"]
}
```

---

### Segment 2: Flagship Independent Climbing & Calisthenics Gyms (US)
* **MCF Allocation:** `3-5` setter/coach tester jars (Wave 1A) -> Batch 2 wholesale waitlist
* **Discount Structure:** `$5.00` Amazon coupon via Attribution QR/link (or max `10%` named gym code if requested)

| Field | Value |
|-------|-------|
| Name | `Wave 1A - Flagship Independent Gyms (US)` |
| Icon | `building` |
| Language | `lead` |
| Country | `US` |

**Targeting:**
```json
{
  "industries": ["climbing", "sports", "fitness"],
  "keywords": ["bouldering gym", "rock climbing gym", "indoor climbing", "calisthenics gym", "street workout studio"],
  "roles": ["head setter", "route setter", "owner", "founder", "general manager", "retail manager"],
  "countries": ["US"]
}
```

---

## Wave 1B (Launch Mon, Jan 11-18, 2027 | Post-Winter Break, 3-5+ Vine Reviews)

### Segment 3: University Climbing Clubs & Regional Comps (US)
* **MCF Allocation:** `4-6` jars (Wave 1B)
* **Verification Note:** Always run `.edu` and club officer emails through a verifier first (high annual graduation turnover).
* **Discount Structure:** Live `$5.00` Amazon coupon via club Attribution link (or max `10%` club code so stacked discount never exceeds `$8.00`).

| Field | Value |
|-------|-------|
| Name | `Wave 1B - University Climbing Clubs (US)` |
| Icon | `trophy` |
| Language | `lead` |
| Country | `US` |

**Targeting:**
```json
{
  "industries": ["education", "sports", "nonprofit"],
  "keywords": ["university climbing club", "collegiate climbing", "climbing team", "bouldering competition", "campus recreation climbing"],
  "roles": ["president", "captain", "organizer", "club officer", "event coordinator"],
  "countries": ["US"]
}
```

---

## Wave 2 (Launch Late Jan 2027 | Gate: 8-10+ Reviews at >=4.3 Stars)

### Segment 4: Niche Gear Blogs & Review Editors (US)
* **MCF Allocation:** `5-6` review jars (plus remaining `15-18` jars allocated to top-converting Wave 1 channel; `40` jars total cap across all waves)
* **Targets:** *99Boulders*, *ClimbingNest*, *ConquerYourCrux*, *FenrisFour*, *Climbing.com*, climbing/calisthenics Substack newsletters, and `"best climbing hand balm"` review authors.

| Field | Value |
|-------|-------|
| Name | `Wave 2 - Gear Blogs & Review Editors (US)` |
| Icon | `newspaper` |
| Language | `lead` |
| Country | `US` |

**Targeting:**
```json
{
  "industries": ["media", "publishing", "outdoor gear", "sports"],
  "keywords": ["climbing gear review", "climbing blog", "bouldering blog", "calisthenics blog", "hand balm review", "outdoor gear editor"],
  "roles": ["gear editor", "editor", "writer", "author", "founder", "reviewer"],
  "countries": ["US"]
}
```

---

## Post-Warmup Sending Ramp (Per Cold Mailbox)

* **Dec 20 - Jan 3:** Warmup only (`0` cold emails).
* **Days 1-3 (Jan 4-6):** `5` cold emails/day per mailbox.
* **Days 4-7 (Jan 7-10):** `10` cold emails/day per mailbox.
* **Week 2+ (Jan 11+):** `15` cold emails/day per mailbox.
