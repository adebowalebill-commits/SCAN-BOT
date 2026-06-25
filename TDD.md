# Test-Driven Development (TDD) Protocols & Specifications

This document outlines the TDD approach and the specific test cases required for the SCAN BOT.

## Bot Requirements
The bot is designed to scan X (formerly Twitter) for new or emerging crypto projects and extract specific contact and social information.

**Filters:**
- Niche: Crypto projects
- Metric: Fewer than 500 followers

**Data to Extract:**
- Name
- Email
- DM Status (Open/Closed)
- Website
- Telegram (TG) link
- Discord link

---

## Test Suite Specifications

### 1. X (Twitter) Data Fetching & Search
**Description:** Verify the bot can successfully search and retrieve profiles based on specific "crypto" queries.
- **Test 1.1:** Mock the X API or Scraper endpoint with a query for "crypto". Verify the function returns a valid list of user profiles.
- **Test 1.2:** Handle rate limiting gracefully. Mock a rate-limit response (e.g., HTTP 429) and verify the bot pauses, backs off, or retries appropriately without crashing.

### 2. Follower Count Filtering
**Description:** Verify the bot correctly filters out projects that have 500 or more followers.
- **Test 2.1:** Pass a list of mock profiles with follower counts: `[45, 499, 500, 10500]`.
- **Expected Output:** The filtering function strictly returns only the profiles with `45` and `499` followers.

### 3. Data Extraction & Parsing
**Description:** Verify the bot accurately extracts the required data points from a profile's metadata and biography text.
- **Test 3.1 (Name):** Extract the profile's Display Name and Handle.
- **Test 3.2 (Email):** Parse the profile bio and text for valid email addresses using regex (e.g., identifies `contact@crypto.io` but ignores malformed strings).
- **Test 3.3 (DM Status):** Evaluate the profile's `can_dm` flag (or equivalent scraper attribute) and correctly return a boolean or string (`Open` / `Closed`).
- **Test 3.4 (Website):** Extract the URL from the profile's designated website/URL field. (Bonus: Test for resolving/unshortening `t.co` links).
- **Test 3.5 (Telegram):** Parse the bio and link fields using regex to accurately find and return `t.me/` or `telegram.org/` links.
- **Test 3.6 (Discord):** Parse the bio and link fields using regex to accurately find and return `discord.gg/` or `discord.com/` links.

### 4. End-to-End Integration
**Description:** Verify the entire pipeline works harmoniously.
- **Test 4.1:** Provide a mocked end-to-end dataset of 5 mixed search results. Ensure the bot filters them down to the correct subset (<500 followers) and outputs a structured JSON array or CSV row containing exactly: `[Name, Email, DM_Status, Website, TG, Discord]`.

---

## TDD Workflow Protocol
1. **Write the Test**: Before building the bot's logic, write failing unit tests for the filtering, parsing, and API layers as defined above.
2. **Run the Test**: Ensure they fail (*Red phase*).
3. **Write the Code**: Implement the scraper, regex parsers, and filtering functions to make the tests pass.
4. **Run All Tests**: Ensure the new tests pass without breaking existing ones (*Green phase*).
5. **Refactor**: Clean up the parsing logic, optimize regex, and ensure robust error handling.
