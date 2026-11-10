---
name: app-store-connect
description: Drive App Store Connect in the owner's Chrome for an iOS submission: subscriptions and groups, prices, consumables, privacy label, age rating, the version page, review notes, and what only the owner may click. Use when asked to set up or check App Store Connect, create in-app purchases or subscriptions, fill the privacy label or age rating, prepare a version for review, or "drive for me" in App Store Connect. Also the submission order (deploy, products, build, screenshots, submit) and the Apple rules that bite.
---

# App Store Connect, driven from Chrome

Learned on the first Weightlifting Analytics submission (Nov 2026): 13 subscriptions in three groups, 4 consumables, the privacy label, the age rating and a full version page were set up by the agent in Chrome, with the owner signed in. This is what worked, what failed, and the order to do it in. App identifiers, copy and review notes for that app live in the repo's `docs/app-store.md`; the rejection-risk audit is the `app-store-review` skill.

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
- Usage limits hit twice on the long drive. End each reply with a "left, in order" list so a cold "continue" resumes without re-reading.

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
   - **App Store Localization** → "+" → English (U.K.) → Display Name (30 chars) and Description (45 chars) → Save in the dialog, THEN the page Save (second click).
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

The auto-mode classifier refused them, and they are legal or account-level anyway; put them in the "left, in order" list with the exact path:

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
