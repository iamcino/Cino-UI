# Email templates

Nineteen templates in the kit's look, for any sending service. Each is one HTML file and one plain text file, in `vi/` and `en/`. Those marked AD carry `[QC]` or `[AD]` in the subject.

| Template | Use | Main action |
|---|---|---|
| **Joining and leaving** | | |
| `confirm` | Asks a new subscriber to confirm, says how often you write | One button |
| `welcome` | First mail after sign-up, three steps | One button |
| `win-back` AD | Asks a quiet subscriber: keep, one a month, or stop | Three rows |
| `goodbye` | Confirms an opt-out, with both times. Keep it free of offers | Undo link |
| **News** | | |
| `launch` AD | New product or version: picture and three points | One button |
| `newsletter` AD | One main story, two short ones | One button, two links |
| `letter` AD | A note from a person, no pictures | One link |
| `recap` | The reader's own month or year in three numbers | One button |
| **Offers** | | |
| `offer` AD | Discount: both prices, code, end date and terms in plain sight | One button |
| `collection` AD | Four products, two a row | One button, four links |
| `cart` AD | What was left in the cart, sent once | One button |
| `back-in-stock` AD | The alert a reader asked for, sent once | One button |
| `referral` AD | Both rewards and the condition up front | One button |
| `event` AD | Invitation: when, where, length, cost | One button, calendar link |
| **After buying, and surveys** | | |
| `follow-up` | Three tips after a purchase or install | One button |
| `review` | Asks for an honest review | One button |
| `survey-score` | "Would you recommend", 0 to 10 | Eleven numbers |
| `survey-rating` | One question, five answers in words | Five rows |
| `survey-start` | A longer survey: number of questions, minutes, and the first question | Four rows |

## Use

1. Copy the files and fill every `{{name}}`. `templates.json` lists what each template is for, its subject, preheader and names; `sample.json` has example values. Escape the values for HTML, or let `--values FILE` do it.
2. Host `logo-light.png` and `logo-dark.png` (or your own, 96px, shown at 32px) and the picture (1104x620, shown at half size) on https. Product pictures are square, 536px.
3. Send HTML and plain text together (`multipart/alternative`).

`--out DIR --accent purple` writes the whole set in another accent (blue, green, orange, pink, purple).

## In a material

`--material porcelain --out DIR` writes the set in one of the kit's materials: `porcelain`, `glass`, `paper`, `ink`, `christmas`, `tet` or `cinder`, light and dark. Colours, corners and the edge of the button are those of the material, and its scene closes the card, below the message, so the text comes first and loads first.

- Host `scene-light.jpg` and `scene-dark.jpg` from the folder (1200x376, 14 to 75 KB) and fill `{{scene_light_url}}` and `{{scene_dark_url}}`.
- The scene has no words and an empty `alt`: with pictures blocked nothing is lost.
- Christmas and Tết are for their season.
- One material per brand. Take the one your app or page uses.
- Outlook for Windows draws the button as a plain rectangle in the same colour.
- `python tools/web_email.py --art` cuts the scenes anew when a painting changes.

## Make a new mail

A mail is a short JSON file of blocks. The tool adds the header, footer, opt-out, dark colours, Outlook code and plain text, so nobody writes HTML. The files in `vi/` and `en/` are generated: change `specs/*.json` or `tools/web_email.py`, not the HTML.

```json
{
  "$schema": "spec.schema.json",
  "use": "Tell customers about new opening hours",
  "group": "news",
  "advertising": false,
  "subject": { "vi": "Giờ mở cửa mới từ {{start_date}}", "en": "New opening hours from {{start_date}}" },
  "preheader": { "vi": "Mở thêm tối thứ Bảy.", "en": "Now open Saturday evenings." },
  "blocks": [
    { "type": "title", "text": { "vi": "Giờ mở cửa mới", "en": "New opening hours" } },
    { "type": "facts", "rows": [
      { "label": { "vi": "Thứ Hai đến thứ Sáu", "en": "Monday to Friday" }, "value": "8:00 - 18:00" },
      { "label": { "vi": "Thứ Bảy", "en": "Saturday" }, "value": "8:00 - 21:00" } ] },
    { "type": "button", "label": { "vi": "Xem đường đi", "en": "Get directions" }, "url": "https://example.com/map" }
  ]
}
```

```
python tools/web_email.py --spec my.json                 # check it: errors name the block
python tools/web_email.py --spec my.json --design look   # look at it, light and dark
python tools/web_email.py --spec my.json --out mail      # the mail, HTML and plain text
```

Text is a string, or `{"vi": ..., "en": ...}`. A `url` is an https address or a field. `spec.schema.json` is the same rule set for editors and tools.

| Block | For | Keys |
|---|---|---|
| `eyebrow` | A small line above the title | `text` |
| `title` | The one heading of the mail | `text` |
| `heading` | A heading further down | `text` |
| `text` | A paragraph | `text` |
| `note` | Small print: terms, help, a promise | `text` |
| `button` | The main action, one at most | `label`, `url` |
| `link` | A second, quieter action | `label`, `url` |
| `image` | A wide picture, 1104x620 | `src`, `alt` |
| `list` | Two to four points | `items` (list of `title`, `text`), `numbered` optional |
| `facts` | Labels and values: price, date, code | `rows` (list of `label`, `value`) |
| `stats` | Two or three big numbers | `items` (list of `value`, `label`) |
| `story` | A linked headline with one line of text | `title`, `text`, `url` |
| `products` | Products: rows with a price, or a grid of two a row | `items` (list of `name`, `price`, `image`, optional `url`), `layout` optional |
| `choices` | One answer per row, two to six | `options` (list of `label`, `url`) |
| `score` | 0 to 10. The number is added to the end of url | `url` |
| `signature` | Who wrote a letter | `name`, `role` |

An AI assistant should start from [the skill](../../tools/skills/cino-ui-email/SKILL.md).

## Into Figma

`python tools/web_email.py --design DIR` writes each mail as one self-contained page with the pictures inside, `name.html` (light) and `name.dark.html`. Import them with the Artifact to Figma plugin, or drop in a ZIP of the folder.

- Every block has a `data-figma-name`, so layers are called Card, Title, Button, Product, Footer.
- The colours are there as variables with a Light and a Dark mode. The plugin matches them to the layers by value.
- For the phone version import at 390px. Shrinking the desktop frame does not wrap the 0-10 row.
- Keep these when you change the generator, the plugin relies on them: `role="presentation"` on layout tables and not on data tables, `width:100%` with `max-width:600px` on the content, a button that is a cell with a background around a `display:block` link.

## What the templates take care of

- One main action per mail, and everything important is text, so the mail works with pictures blocked.
- 16px text, 14px at the smallest, buttons and links at least 44px tall, no sideways scrolling at 320px.
- Dark colours where the mail program supports `prefers-color-scheme`. Others keep the light colours or darken them their own way.
- The end of each mail says why the reader gets it, who sent it and how to stop, with "fewer emails" as a second choice.
- No countdown, no fake reply subject, no guilt wording on the opt-out. Keep it that way when you fill in the text.

## What the sender has to do

- **Keep the promises in the text.** `cart` and `back-in-stock` say they are sent once, `win-back` says when the mails stop, `confirm` says how often you write.
- **Repeat or remove product rows** to match the real number of products. Each sending service has its own loop syntax.
- **One-click unsubscribe headers.** `List-Unsubscribe` and `List-Unsubscribe-Post` (RFC 8058) next to the link in the mail. Gmail asks this of anyone sending about 5,000 mails a day or more to Gmail users, honoured within 48 hours, with a spam rate below 0.3%: <https://support.google.com/mail/answer/14229414>.
- **Count a survey answer only after the reader confirms it.** Security scanners open links in mail. `{{survey_url}}` is an address that ends right before the answer (`https://example.com/survey?answer=`). Open a page with that answer already picked and store it on "Send". The same goes for the unsubscribe page.
- **Read the replies.** The mails say that a reply reaches you.
- **Vietnam, Decree 91/2020/ND-CP**, checked 2026-12-22: `[QC]` or `[AD]` first in the subject of advertising mail (already in the templates marked AD), sender details right before the opt-out, opt-out by web, mail and phone, a confirmation without advertising after an opt-out, at most three advertising mails per address in 24 hours unless agreed otherwise. A replacement decree is being drafted, so check the rules in force before a campaign. If you put an offer in `welcome` or a survey, add the label there too. This is not legal advice.

Checked in Chromium at 320, 375 and 720px, light, dark and with pictures blocked (320px in English and dark, the rest in Vietnamese). Not yet checked in Outlook, Gmail or Apple Mail: send yourself a test first.

## Why these

- Mails a reader's own action sets off do best. In Omnisend's 2025 data the conversion rate was 6.72% for back in stock, 2.11% for welcome and 1.72% for an abandoned cart: <https://www.omnisend.com/blog/email-marketing-benchmarks/>.
- Too many mails is the first reason to unsubscribe (67% in a 2025 survey of 1,000 US consumers), hence "fewer emails" and `win-back`: <https://www.litmus.com/blog/why-your-best-marketing-channel-is-driving-customers-away>.
- Putting the first survey question in the mail raised completed surveys from 24.4% to 29.1% in a randomised test: <https://www.surveypractice.org/article/2791-improving-survey-response-rates-the-effect-of-embedded-questions-in-web-survey-email-invitations>.
