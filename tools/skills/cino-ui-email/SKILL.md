---
name: cino-ui-email
description: Write a marketing, advertising or survey email in the Cino UI look, or import one into Figma.
version: 3
---

# Email in the Cino UI look

Paths in this file are those of the kit: https://github.com/iamcino/Cino-UI. An app that
has the crate finds `src/`, `ui/` and `tools/` in it too; read the rest there.

You write a short JSON file. `tools/web_email.py` makes the HTML, the plain
text and the dark version. Never write or edit the HTML yourself: mail programs
break on ordinary web code, and the generated files are overwritten.

## Steps

1. **Pick the nearest template.** Read `web/email/templates.json` (`use` says
   what each is for). If one fits, only fill its fields: go to step 4.
2. **Copy its spec** from `web/email/specs/` to your own file and change the
   blocks. The block list is in `web/email/README.md`.
   If the brand's app or page uses a material (porcelain, glass, paper, ink,
   christmas, tet, cinder), add `--material <id>` to `--design` and `--out`.
   Its scene stands below the message; do not add a picture for decoration.
3. **Check**: `python tools/web_email.py --spec my.json`. It prints one line
   per problem with the block's number. Fix and repeat until it says "is fine".
4. **Look**: `--spec my.json --design look`, then open `look/vi/my.html` and
   `look/vi/my.dark.html` at 375 and 720px. Fields without a value show
   sample text, or their name in brackets. For a kit template leave `--spec` out.
5. **Deliver**: `--spec my.json --out mail`. `--values values.json` with
   `{"vi": {...}, "en": {...}}` fills the fields; without it they stay `{{name}}`.
6. **Figma**: give the pages from step 4 to the Artifact to Figma plugin.

## What makes it good

- One mail, one thing to do. Order: title, why it matters to the reader, the
  facts, the button, small print.
- Title: what the reader gets or must know, under 50 characters. The subject
  says the same thing and the preheader adds to it.
- One strong picture or one large number at the top, not both, and the mail still
  says everything when pictures are blocked.
- For an occasion, one fold or one seal is enough to say "envelope" or "gift".
- Prices, dates, conditions and places go in `facts`, not in a sentence.
- A button says what happens: "Xem giỏ hàng", not "Bấm vào đây".
- `advertising: true` for anything that sells or promotes. The label and the
  opt-out come by themselves.
- Write Vietnamese and English separately, each as a native speaker would.
  Both use the same fields.

## Never

- Invent a price, date, discount, review, number or company detail. Use a
  field such as `{{end_date}}` and tell the person which fields to fill.
- False urgency, countdowns, a fake "Re:", or wording that shames the reader
  for saying no.
- Promise what the sender may not keep: "sent once" and "we read every reply"
  must be true for them.
- Tell the person it works in Outlook, Gmail or Apple Mail unless it was tried
  there. Suggest a test mail.

## Report back

The files, the fields still to fill, and what the sender must set up
(unsubscribe headers, https pictures): see "What the sender has to do" in
`web/email/README.md`.
