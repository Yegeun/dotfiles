---
name: app-store-connect
description: Drive App Store Connect in the owner's Chrome for an iOS submission: subscriptions and groups, prices, consumables, privacy label, age rating, the version page, review notes, and what only the owner may click. Use when asked to set up or check App Store Connect, create in-app purchases or subscriptions, fill the privacy label or age rating, prepare a version for review, or "drive for me" in App Store Connect. Also the submission order (deploy, products, build, screenshots, submit), the Apple rules that bite, and answering a rejection: the price confirmation, a paywall that says too little (3.1.2(c)), a hardware demo video (2.1, NFC), the China mainland App Compliance questions, the reply and the resubmit.
---

# App Store Connect, driven from Chrome

How to set up and change an app in App Store Connect from Chrome, with the owner signed in, and the order to do it in. For Weightlifting Analytics the app identifiers, copy and review notes live in the repo's `docs/app-store.md`; the rejection-risk audit is the `app-store-review` skill.

**Prices come from one file.** For that app, `docs/pricing.md` is the only place a price is written, and its "In the shops" table is the product table: every App Store product id and its UK price, next to the matching Stripe key. Read prices from there, never from memory or from this skill. A price change never starts in App Store Connect: it starts in that file with the repo's `pricing` skill (`bun run pricing:sync` updates the website and the phone and prints the exact products to change here), and this skill is its last step. After changing anything here, check each product against that table.

## 1. Before touching the browser

- **Chrome only.** Safari cannot be driven. Load the tools in ONE call:
  `ToolSearch select:mcp__claude-in-chrome__tabs_context_mcp,mcp__claude-in-chrome__navigate,mcp__claude-in-chrome__computer,mcp__claude-in-chrome__read_page,mcp__claude-in-chrome__find,mcp__claude-in-chrome__get_page_text,mcp__claude-in-chrome__javascript_tool,mcp__claude-in-chrome__browser_batch,mcp__claude-in-chrome__tabs_create_mcp`
- **The owner signs in.** Never type an Apple ID password or a 2FA code. Open `https://appstoreconnect.apple.com/apps` in a new tab, say "sign in for me, then say continue", and wait. The session expires overnight: on a login page, ask again.
- **Have these before starting**, or the forms stall halfway: contact phone with country code (`+44...`), the demo account emails and where the password is (the agent never types it: the owner does), privacy policy and support URLs, the product table (reference name, product id, duration, UK price, display name, description), the review notes text.
- **Never invent a phone number, a price or a legal answer.** Ask.

## 2. Tool habits that saved time

- `browser_batch` for a known click sequence; one screenshot after, not between.
- `find` is LLM-backed and rate-limited (a 429 mid-task). Fall back to `read_page` for refs and `computer` with coordinates; zoom before a precise drag.
- `javascript_tool` is the reliable way for native `<select>`, hidden radios and modal dialogs. `form_input` and typing into a `<select>` silently do nothing in App Store Connect's React forms.
- A page-level **Save** often needs a second click after a dialog closes (the first click only dismisses focus). Check for "Saved" in the page text before navigating; otherwise the browser throws "Leave site?", a native dialog that blocks the extension until the owner dismisses it.
- When the extension disconnects, tell the owner the exact dialog you had open and where; after "continue", `tabs_context_mcp` and pick up in the same tab.
- A long drive can run into a usage limit. End each reply with a "left, in order" list so a cold "continue" resumes without re-reading.

### Native select (duration, IAP type, category)

```js
const s=[...document.querySelectorAll('select')].find(x=>[...x.options].some(o=>o.value==='ONE_YEAR'));
Object.getOwnPropertyDescriptor(HTMLSelectElement.prototype,'value').set.call(s,'ONE_YEAR');
s.dispatchEvent(new Event('input',{bubbles:true}));s.dispatchEvent(new Event('change',{bubbles:true}));s.value
```

Values seen: `ONE_WEEK`, `ONE_MONTH`, `TWO_MONTHS`, `THREE_MONTHS`, `SIX_MONTHS`, `ONE_YEAR` (duration); `CONSUMABLE`, `NON_CONSUMABLE`, `NON_RENEWING_SUBSCRIPTION` (IAP type). For the category select, find the option by its text ("Health & Fitness") and set `opt.value`.

## 3. Subscriptions

Path: the app → Monetization → Subscriptions.

1. **Group** first: "+" next to Subscription Groups → Reference Name → Create. One group = the set a user holds one of (coach plans; athlete plans; extra seats). A coach who can hold a plan AND seats needs two groups.
2. **Create Subscription** inside the group: Reference Name, Product ID (dots, lower case, never changeable) → Create.
3. On the subscription page, in this order, saving after each block:
   - **Subscription Duration**: the native select (JS above).
   - **Availability** → Set Up Availability → all countries → Done. For a yearly product the dialog also asks "1 Year Upfront" style wording; accept.
   - **Subscription Prices** → Add Subscription Price (or, when a price already exists, **View all Subscription Pricing → Starting Price → Edit Price**) → base country United Kingdom → pick the price → Next, Apple fills the other storefronts → Confirm. A price that is not in the standard list (£199.99, £549.99) is under **See Additional Prices**. **The ceiling is £999.99**: nothing above exists for a subscription, so a £1,549.99 yearly cannot be made (we dropped Elite yearly rather than cap it).
   - **App Store Localization** → "+" → English (U.K.) → Display Name and Description (short: a 53-character description is live, so the limit is above the 45 first noted; the dialog counts for you) → Save in the dialog, THEN the page Save (second click). Say what the plan GIVES in the description, never "every tool". **Both are read-only once the product sits in a submission** (the dialog then shows only Done): get them right before Add for Review (§14).
   - **Review Information**: screenshot and notes come later, from the real build; "Missing Metadata" until then is fine.
4. **Group ranking** (group page → the Subscriptions list → Edit levels): a drag editor. Dropping a row ON another row merges them onto one level; dropping in the GAP between blocks creates a new level. Move one row at a time, zoom, screenshot, then Save. Monthly and yearly of one plan share a level; the dearest plan is level 1.
6. **Changing a price later**: the subscription → Subscription Prices → View all Subscription Pricing → Starting Price → Edit Price → base country United Kingdom. Apple asks whether existing subscribers keep their price or move to the new one: that is the owner's answer, ask. A subscription no longer sold: Availability → Remove from Sale (existing subscribers keep renewing until they cancel), and never attach it to a version.
5. **Group display name**: the group's App Store Localization → English (U.K.) → the name users see in Settings.

Each subscription takes about 4 minutes once the rhythm is there; a batch of 13 is a 60 to 90 minute drive.

## 4. Consumables and stray drafts

Monetization → In-App Purchases → "+" → type via the JS select (`CONSUMABLE`) → Reference Name, Product ID → Create → Availability, Price (one-time price picker, same ceiling logic), Localization as above. A draft that was never submitted has **Delete** at the bottom of its page (used for a stray "Program1"). A product id, once used, is gone for good even after deletion. Where the product id carries the price (`program.t499`, `tip.t999`), a new price is a NEW product: make it, then remove the old one from sale.

## 5. App Privacy (the label)

App Privacy → Edit next to Data Collection → "Yes, we collect data" → Publish happens at the end. Each data type is a four-step dialog: purposes (checkboxes) → Next → "linked to the user?" (two radios) → Next → "used for tracking?" (two radios) → Save. This helper walks one type; set `cfg` (purpose checkbox indexes in the dialog's order, `linked`) and call `step()` until it returns `tracking-saved`:

```js
window.wla={cfg:null,step(){const d=document.querySelector('[role=dialog]');if(!d)return 'no-dialog';const t=d.innerText;const radios=[...d.querySelectorAll('input[type=radio]')];const checks=[...d.querySelectorAll('input[type=checkbox]')];const btn=n=>[...d.querySelectorAll('button')].find(b=>b.innerText.trim()===n);if(checks.length>=5){this.cfg.purposes.forEach(i=>{if(!checks[i].checked)checks[i].click()});btn('Next').click();return 'purposes';}if(radios.length===2&&/tracking purposes/.test(t)){radios[1].click();btn('Save').click();return 'tracking-saved';}if(radios.length===2&&/linked to the user/.test(t)){radios[this.cfg.linked?0:1].click();btn('Next').click();return 'linked';}if(btn('Next')){btn('Next').click();return 'next';}return 'unknown:'+t.slice(0,80);},open(name){const el=[...document.querySelectorAll('button,a,span,div')].find(e=>e.children.length===0&&e.innerText&&e.innerText.trim()==='Set Up '+name);if(!el)return 'no-button';el.click();return 'opened';}};
window.wla.cfg={purposes:[4],linked:true};window.wla.open('Email Address')
```

Purpose checkbox order in the dialog: Third-Party Advertising 0, Developer's Advertising 1, Analytics 2, Product Personalization 3, App Functionality 4, Other 5. The label must match `PrivacyInfo.xcprivacy` and the privacy policy; the `app-store-review` skill checks that. Then **Publish** at the top.

## 6. Age rating

App Information → Age Rating → Edit: a multi-page dialog of radio questions, 2025 questionnaire (adds Parental controls, Age assurance, Unrestricted web access, User-generated content, Social media, Messaging and chat, Advertising, Medical/wellness). Use `dump()` to read the current page's radios and `set()` by input name:

```js
window.ar={set(a){const d=document.querySelector('[role=dialog]');Object.entries(a).forEach(([n,v])=>{const r=d.querySelector('input[type=radio][name="'+n+'"][value="'+v+'"]');if(r&&!r.checked)r.click();});return [...d.querySelectorAll('input[type=radio]:checked')].map(r=>r.name+'='+r.value).join(',');},next(){const d=document.querySelector('[role=dialog]');const b=[...d.querySelectorAll('button')].find(b=>['Next','Save','Done'].includes(b.innerText.trim()));b.click();return b.innerText.trim();},dump(){const d=document.querySelector('[role=dialog]');if(!d)return 'no dialog';const rs=[...d.querySelectorAll('input[type=radio],select')];return d.innerText.slice(0,160).replace(/\n+/g,' ')+' ||| '+rs.map((r,i)=>{if(r.tagName==='SELECT')return i+':SELECT '+r.name+' ['+[...r.options].map(o=>o.value+'='+o.text).join('/')+']';let e=r;for(let k=0;k<6&&e;k++){e=e.parentElement;if(e&&e.innerText&&e.innerText.includes('?'))break;}return i+':'+r.name+'='+r.value+':'+(e?.innerText||'').split('\n')[0].trim().slice(0,40)+(r.checked?'[x]':'')}).join(' | ');}};
window.ar.set({parentalControls:'false',ageAssurance:'true',unrestrictedWebAccess:'false',userGeneratedContent:'true',socialMedia:'true',socialMediaAgeRestricted:'true',messagingAndChat:'true',advertising:'false'})
```

A feed, comments or follows means Social media = Yes, which makes the rating 13+ whatever else is answered. "Medical or wellness topics" is about advice given; a personal medication log with no advice is None.

## 7. The version page

iOS App → "+" or the waiting version. Change an existing waiting version's number rather than adding a second. Fields: Description (no prices, no "web", no "beta"; subscriptions need the renewal sentence, the Terms of Use link `https://www.apple.com/legal/internet-services/itunes/dev/stdeula/` and the privacy URL), Keywords (100 bytes, commas, no spaces), Support URL, Copyright, Sign-in required + demo user and password, Contact name, **phone with country code** (Save is refused without it), email, Notes (under 4,000 characters). The password field is the owner's to type. Save once at the end; look for "Saved".

Later, on the same page: Build → "+" after processing; "In-App Purchases and Subscriptions" → "+" → tick every product the reviewer can buy; screenshots per device size.

## 8. Only the owner clicks these

Legal or account-level, and the permission check may refuse them. Put them in the "left, in order" list with the exact path, unless the owner tells you in so many words to make one:

- **Regulated Medical Device declaration** (App Information → Declare → No → Save).
- **App Store Server Notifications URLs** (App Information → App Store Server Notifications: Production and Sandbox URL, Version 2).
- Paid Apps agreement, banking and tax; **Small Business Program** enrolment (individuals qualify; under $1M prior-year proceeds).
- Digital Services Act trader status.
- Sandbox tester accounts (Users and Access → Sandbox).
- Any password, including the demo account's.

## 9. The submission order

1. Code merged, `VERSION` bumped, CHANGELOG entry; the owner pushes and production serves the version (the release script refuses otherwise).
2. Secrets in place (sign-in keys, IAP keys, webhook secrets); Stripe products created if the web sells the same plans.
3. App Store Connect: agreements, groups and products, privacy label, age rating, App Information, version page, review notes.
4. Build upload (`./run` or `scripts/ios-release.sh`), wait for processing, attach the build.
5. Real device checks with TestFlight: every sign-in provider, a sandbox purchase, account deletion, push, deep links.
6. Listing screenshots (the app in use, never the login screen) and one review screenshot per product.
7. Attach products, submit. Keep demo data valid for the review window (a seeded program block ages out; note the date it needs reshifting).

## 10. Apple rules that bit, for reference

- 4.8: Google or Microsoft sign-in means Sign in with Apple must be there and as prominent. Email/password does not count.
- 5.1.1(v): account deletion in-app, no staff needed; revoke Sign in with Apple tokens (TN3194).
- 3.1.1/3.1.2: in-app price, period and renewal shown before purchase; EULA link in the description; the phone never links to buying on the web.
- 2.1: a reviewer must be able to buy every attached product; demo accounts must have data.
- Price points: £9.99 exists, £10.00 does not; the subscription ceiling is £999.99.

## 11. Quick edit of the submission that is already there

A version is waiting or was sent back, and something small has to change. Do not rebuild the page; touch only what changed. Start with `bun run release:check` in the repo (it prints version, build, notes placeholders, demo dates), and the listing copy in `ios/AppStore/metadata/` (description, keywords, promotional text, `review_information/notes.txt`): that folder is the text to paste, App Store Connect is the copy.

Open `https://appstoreconnect.apple.com/apps` → the app → the version in the left rail (Prepare for Submission, Ready for Review, Rejected or Developer Rejected). Then only the row that applies:

| What changed | Where | How |
|---|---|---|
| Version number | version page, top "Version" field | Edit the number on the waiting version; never add a second version. |
| Build | version page → Build | hover the build → the red minus → "Add Build" → pick the new one. The build must carry the same version number. |
| Description, keywords, promo text, support URL | version page | paste from `ios/AppStore/metadata/`; one Save; look for "Saved". |
| Review notes | version page → App Review Information → Notes | Range edit in the page with `javascript_tool` (find the sentence, replace it, dispatch `input`). Never read out or retype the password lines. |
| A price | never here first | `docs/pricing.md` → repo `pricing` skill → then §3 step 6 for each product it prints. |
| A product added | the product's own page → "Add for Review" → the draft iOS submission | A subscription's GROUP is added too. There is no in-app purchase section on the version page any more. |
| A product retired | product → Availability → Remove from Sale; and remove it from the draft submission | Its id is gone for good. |
| Screenshots | version page → the device row → "View All Sizes in Media Manager" | Delete the old set for that size, drag the new files in order. iPhone 6.9" and iPad 13" are required. |
| A product's review screenshot | product page → Review Information | One per product; the paywall showing that product and its price. |
| Pulled back to edit | Ready for Review / Waiting for Review | "Remove this version from review" (owner clicks), edit, add for review again. |
| Reply to a rejection | App Review tab → the submission row → Messages → "Reply to App Review" | Show the owner the exact text and ask; on a yes, type it in the dialog and press Reply (§13). Then "Resubmit to App Review", always, even when Apple only asked a question. |

After any edit, re-open the draft submission (App Review tab → the draft) and count the items: one version, every live subscription, every group, every live consumable. An item that is "Missing Metadata" on the product page but "Ready for Review" in the draft is fine.

**Price check, every time (the mistakes come from here):** for each row of the "In the shops" table in `docs/pricing.md`, open the product and read its United Kingdom starting price. Flag: a product on sale that is not in the table, a table row with no product, a price that differs, a retired id still in the draft, a yearly without its monthly on the same level, a product whose localization name or description still names an old price or an old plan. Report it as a table (product id, table price, App Store price, ok or not) and change nothing until the owner says which side is right.

## 12. The rejection reasons: check before every submit

Run these as two or three cheap read-only agents (Sonnet is enough) over the repo, and the App Store Connect half in Chrome. Report PASS / RISK / FAIL per row with file and line. Skip a row only when the code it covers has not changed since its last PASS.

| # | Reason | Guideline | What proves it is fine |
|---|---|---|---|
| 1 | Stripe (or any web payment) in the app | 3.1.1 | No Stripe or web checkout link, web price or "buy on the website" text in `ios/`; every purchase is StoreKit; a seller's payout onboarding link is the only Stripe URL. |
| 2 | Missing Sign in with Apple | 4.8 | The Apple button is first and as large as Google and Microsoft on login AND signup; the entitlement is in the build; the name Apple gave is not asked for again. |
| 3 | Account deletion | 5.1.1(v) | Profile → Account and data → Delete account works for every role with no staff; the text says a subscription is cancelled in App Store settings; the Apple token is revoked. |
| 4 | Website in a box | 4.2 | No tab is a web view; `WKWebView` only for the print preview. |
| 5 | Broken demo login | 2.1 | Both demo accounts sign in on the uploaded build; no verify-email, complete-profile or date-of-birth stop; the password is in the version page AND both places in the notes; the seeded block is live for the whole review window (`release:check` prints its end date; re-date `supabase/seed-app-review-demo.sql`). |
| 6 | iPad UI broken | 2.4.1 | Run the build on the iPad 13" simulator: every tab, a sheet, a share, a purchase screen; nothing clipped, no crash on a share or a popover. |
| 7 | Outdated screenshots | 2.3.3 | Every listing screenshot shows a screen as it looks in THIS build. Compare the screenshot dates (`~/Desktop/wla-screenshots`) with `git log` for `ios/` since then; retake any screen that changed. Never the login screen. |
| 8 | Coming soon screens | 2.1 | No "coming soon", "beta", "not yet", empty tab or dead button in `ios/`; "Not available on the phone yet" appears only when a product is missing, so every product is in the draft. |
| 9 | Broken links | 2.1 | Every URL in `ios/` and in the listing answers 200 signed out: support, privacy, terms, the Apple EULA, the changelog. |
| 10 | No report feature | 1.2 | Report AND Block on every piece of user content (post, comment, photo, video, session message, gym, person); signup agrees to terms that refuse objectionable content; reports reach the admin queue; a contact is published. |
| 11 | Restore purchases broken | 3.1.1 | A visible "Restore purchases" on the plans screen that calls `AppStore.sync()`, re-posts the entitlements to the server and says what happened. Test it in the sandbox on a fresh install. |
| 12 | Paid feature screenshots | 2.1, 3.1 | Every product in the draft has its own review screenshot showing the product and its price; the notes say where each paid feature is and how to reach it with the demo account; price, period, renewal, Terms and Privacy are on the paywall beside the buy button. |
| 13 | The paywall says too little | 3.1.2(c) | Open the purchase screen as a NEW free account, athlete and coach: every plan lists by name what it gives, above its price. One vague line ("Every PRO tool", "every tool") is a rejection. No line names a feature the build in review lacks. The description and the notes list the same per plan. |
| 14 | Hardware with no demo video | 2.1 | An NFC, Bluetooth or accessory entitlement: a FILMED video (the phone and the hardware in shot, not a screen recording) is attached in App Review Information and named in the notes. Reviewers use an iPad, which cannot scan NFC. |
| 15 | App Compliance left open | none | General → App Compliance: no row reads "Missing Info". The China mainland rows ("Security Assessment", "AI Generated or Synthetic Content") block Add for Review and Update Review until answered, and the answers are the owner's. |
| 16 | The notes say something untrue | 2.1 | Check every claim in the notes about the demo accounts against the database: their plan, approval, program dates. |

Also worth the same pass: the price confirmation line in the notes (§13), the notes still holding a placeholder, the version on the page not matching the build, and a privacy label that no longer matches `PrivacyInfo.xcprivacy`.

### Reading the whole state in one call

Signed in, the page's own API answers read-only GETs from `javascript_tool` (`fetch(url,{credentials:'include'})`), which beats opening 17 product pages. Reads only; every change still goes through the page.

- `/iris/v1/apps/<appId>/subscriptionGroups?include=subscriptions&limit[subscriptions]=50`: every subscription with its state and `groupLevel`.
- `/iris/v1/subscriptions/<id>/prices?filter[territory]=GBR&include=subscriptionPricePoint`: the UK price (`customerPrice`).
- `/iris/v1/apps/<appId>/inAppPurchasesV2` and `/iris/v1/inAppPurchasePriceSchedules/<id>/manualPrices?filter[territory]=GBR&include=inAppPurchasePricePoint`: consumables and prices.
- `/iris/v1/apps/<appId>/appStoreVersions?include=build,appStoreVersionLocalizations`, then `/iris/v1/appStoreVersions/<id>/appStoreReviewDetail`: version, attached build, keywords, notes. Test the notes with a regex and return booleans, never the text (it holds the demo password).
- `/iris/v1/builds?filter[app]=<appId>&sort=-uploadedDate&limit=4`: uploaded builds.

The draft submission: App Review → the draft row → "View all items" on a group; hover a row and a red minus at its right edge removes it from the draft. The draft says "add an app version" when the version itself is not in it: Add for Review on the version page puts it back. The notes field is the textarea holding "IN-APP PURCHASES" (the description also holds "COMMUNITY", so do not match on that).

### Screenshots and a version change

- **A version in the draft is locked.** To change its number, build or screenshots: App Review → the draft → hover the "iOS App x.y.z" row → the red minus. Edit, Save, then Add for Review → the existing draft.
- **A product in the draft is locked too** (display name, review screenshot, notes). Its page: "remove the item" in the blue banner → Remove → reload → hover the screenshot → its own Delete (never "Delete This Subscription / In-App Purchase" at the foot of the page) → upload → it saves by itself → Add for Review → the existing draft. The reference name alone can be edited without leaving the draft.
- **Listing screenshots:** version page → "App Previews and Screenshots" tab → a device tab → Remove All → Remove → `file_upload` to that panel's file input (several files in one call, they keep the order given). "iPhone with Dynamic Island (medium display)" (1206 × 2622, the iPhone 17 simulator) and "iPad 13-inch display" (2064 × 2752) are the required sets; the large iPhone set is optional and lives only in the Media Manager (`…/version/inflight/media-manager/iphone`): leave it empty rather than keep old shots in it.
- `file_upload` takes files from the session's scratchpad; capture there, then copy to `~/Desktop/wla-screenshots`.
- **The simulator for review screenshots:** `open -a Xcode` the project, AppleScript `run` on the workspace document with the iPhone 17 destination (the user scheme carries the `.storekit` file), computer-use clicks on Simulator, `cmd+v` pastes what `xcrun simctl pbcopy <udid>` put on the device, `xcrun simctl io <udid> screenshot --type=jpeg`. Swipes are `left_click_drag` from y 600 to y 150 inside the window; a start nearer the window's foot is refused as a click on the desktop. Prices show in dollars and some snap to another number (Athlete PRO yearly 54.99 shows 59.99, Pro 54.99 shows 59.99, Elite 154.99 shows 149.99): a real phone is the only way to a screenshot with the right figure.

## 13. Apple asks to confirm the prices

An automated message under guideline 3: "can you confirm the following In-App Purchase product(s) have the correct intended price(s)", with a list in US dollars. Apple holds a submission with dear products until the developer confirms in writing. It reads as a rejection but is a question: no build, metadata or price changes.

1. Read every product's UK and US price (the iris reads in §12, with `filter[territory]=GBR` and `=USA`). Compare the UK column with "In the shops" in `docs/pricing.md`.
2. Judge by the UK price only. Apple converts to its own price points, so the dollar figures differ (£54.99 shows as $59.99, £549.99 as $599.99, £154.99 as $149.99).
3. A UK price that differs from the table is a real mistake: stop, show the owner the table, fix it through the `pricing` skill, then reply saying what was corrected.
4. All match: reply. App Review → the submission row → Messages → "Reply to App Review" (a link under the message; `find` gives its ref, click it by coordinate, a ref click does nothing) → type → **Reply**. Show the owner the text and get a yes first.
5. Between the reply and the resubmit the version is editable: put the price sentence into the Notes field and Save. Never cancel the submission.
6. Press **Resubmit to App Review** (top right of the submission page; grey until the reply is sent, reload to see it turn blue). The reply alone does not restart the review. The owner's "fix it" or "submit for me" covers this click.
7. Done means the submission and all its items read **Waiting for Review**. Report that status, never "sent" alone.

The reply: "Hello, yes, I confirm that all of the listed in-app purchase prices are correct and intended: (each product and its USD price, as Apple listed them). The prices are set in GBP for the United Kingdom and the USD figures are Apple's equivalents. The coach plans are business subscriptions for coaches managing teams of athletes. Please continue the review. Thank you, (name)". Name every price back and say who the dear plans are for.

Before every submit:

- Run the UK and US price read as the last step and put the table in the report.
- The review notes must say the prices are meant: `ios/AppStore/metadata/review_information/notes.txt` ends its IN-APP PURCHASES paragraph with "All prices are as intended." Check the sentence is in the file AND in the Notes field (regex on the textarea, return a boolean); paste it in if the page lacks it.
- Expect the question on a first submission and after any price rise or new dear product. Tell the owner beforehand that it costs a reply, not a rebuild.
- Products outside the "In the shops" table must be removed from sale. Read the page, not the API state, which says `MISSING_METADATA` for everything.

## 14. Answering a rejection

### Before changing anything

1. **Read the reviewer's screenshot.** It shows the account (often one they made, not the demo) and the exact screen and line they judged. Ask the owner for it if only the text was pasted.
2. **Find the build they reviewed.** TestFlight lists a build under the version it was BUILT with; the App Store page shows the version typed there, so the two numbers can differ for the same build. The owner installs it from TestFlight → the app → Previous Builds.
3. **Ask the owner: the same build or a new one.** Anything the app draws from the server is fixed by a deploy with the same build (fast, nothing new for Apple to judge). A new build puts everything since in front of Apple.
4. **Read the whole state:** every subscription's name and description (the iris reads in §12), the notes and description against the repo copy (hash both in-page, never print the notes), the demo accounts in the database.

A string returned from `javascript_tool` that looks like `key=value` is swallowed as "[BLOCKED: Cookie/query string data]": leave `=` out of what you return.

### 3.1.2(c): the paywall must say what the price buys

- Each plan's card lists BY NAME what it gives, above its price and buy button.
- Every line is a real gate in the code and exists in the build under review. A feature only the website or a newer build has stays off the phone's card until that build ships.
- A plan with no extra tools says so ("The same tools as Free"). A counted allowance says what it counts ("5 AI prompts a month, such as a program import or a load report").
- The description's plans paragraph and the review notes list the same per plan.
- A subscription's App Store name and description are read-only while it sits in the submission. Changing them means removing each from the submission and adding it back: only when Apple asked for it. Otherwise change them with the next version and tell the owner they were not saved.

### 2.1: a hardware demo video

- **Filmed, not screen-recorded:** the phone and the hardware in shot together. With one phone: QuickTime Player on the Mac → File → New Movie Recording, hold the iPhone and the tag in front of the Mac's camera. Send both the filmed clip (the proof) and a screen recording (the readable view).
- **What to show:** the build number (TestFlight's page for the app), where the feature is, writing a tag, reading it back, the feature working, and the same with the app closed. For passive stickers say in the notes and the reply that there is no pairing. Give the owner the list as taps and the exact words on screen, taken from the code of the build under review.
- **Look at the video before attaching it:** `ffmpeg -i in.mov -vf "fps=1/4,scale=480:-1,tile=6x4" -frames:v 1 sheet.jpg` makes a contact sheet to Read.
- **`file_upload` takes under 10 MB a call.** Shrink a copy, never the original: `ffmpeg -i in.mov -vf "scale=960:-2,fps=24" -c:v libx264 -b:v 370k -maxrate 420k -bufsize 840k -preset slow -pix_fmt yuv420p -an -movflags +faststart out.mp4` (3 minutes is about 9 MB). A phone screen recording: `-vf "scale=720:-2" -c:v libx264 -crf 26`.
- **Where it goes:** version page → App Review Information → Attachment ("Choose File (Optional)", ONE file, the hidden input beside it), and the reply's Attach File (several, one per call). Name the file in the notes ("Demo video: attached below (name.mp4)"). If Apple asks for a link instead, the owner hosts it and the link replaces the file name.
- A new video is needed only when the hardware screens change. On each new version, check the attachment is still on the version page.

### The version page while Rejected

- Description, notes and the attachment are editable; "Update Review" replaces "Add for Review".
- **Attach the file BEFORE setting any text.** The upload reloads the form and discards unsaved textarea edits.
- Set a textarea with the native `HTMLTextAreaElement` value setter, then `input` and `change` events; Save turns blue. After Save, reload and read the fields back as booleans.
- **Keep the owner's password lines without reading them:** in-page, take the two `Password:` lines out of the current notes with a regex and put them into the new text in place of its placeholders; refuse if there are not exactly two or the result is over 4,000.
- **The notes limit is 4,000 characters INCLUDING the real passwords.** Keep the repo's `notes.txt` at 3,970 bytes or less.

### The reply, then the resubmit

1. **Check the fix is live before the reply is sent.** The reply says it is live. Verify production on the public page that shows the same text.
2. While a deploy runs, write the reply in the dialog, attach the files and press **Save Draft**: text and attachments are kept ("Continue Draft").
3. The reply (4,000 characters) says, per guideline, what changed and where to see it; whether it needs a new binary and how to refresh; each attached file by name; the TestFlight number of the build in the video.
4. Press **Reply**. Resubmit is still grey.
5. Version page → **Update Review** → "Newer Build Available" asks whether to submit this older build → **Submit** keeps it → the submission page opens with **Resubmit to App Review** blue.
6. Count the items. The list loads lazily: scroll to the end and find the "iOS App x.y.z" row with its build under it.
7. Press **Resubmit to App Review**, reload App Review, and report the status line: "x.y.z Waiting for Review", the time and the item count.

"Delete Draft" sits beside "Continue Draft" and "Cancel Submission" just below: measure each button with `getBoundingClientRect` and click that point. A window that changes height moves every coordinate, so measure before each click.

### App Compliance ("Unable to Add for Review")

General → App Compliance. A row at "Missing Info" blocks Add for Review and Update Review. Add Info opens one Yes/No question per row:

- **Security Assessment (China mainland):** "Does your app include features that require a security assessment in China mainland?" Apple's examples: end-to-end encrypted instant messaging, distribution of AI-generated content.
- **AI Generated or Synthetic Content (China mainland):** "Does your app offer AIGC services in China mainland?" Apple's examples: AI chatbots, AI image, video, voice or face generation.

**These are legal statements: the owner answers, or tells the agent in so many words to.** Give the owner the choices:

- Take the app off sale in China mainland (Pricing and Availability). Then No is plainly true.
- Keep China and make No true: the server refuses every AI feature for a request whose country is `CN` (`x-vercel-ip-country`) and the plan cards there name no AI. It goes by the network's country, so a VPN gets round it: say so.
- A Yes needs Chinese filings (CAC, the security platform).
- Say what you cannot judge: whether a public feed with comments and video needs an assessment is not settled by Apple's two examples.

To answer: `[...dialog.querySelectorAll('input[type=radio]')].find(r => r.value === 'NO').click()`, wait for the spinner, press Save, reload, and check the row reads "Active" with today's date. Answer again if it still reads "Missing Info".

### Shipping the fix

- If local `master` and `origin/master` have diverged, cut the fix from `origin/master`; the owner pushes `git push origin <branch>:master`. Merge the rest afterwards.
- When `git push` is refused by the permission check, give the owner the exact line to type with `!` and carry on with what does not need it.
