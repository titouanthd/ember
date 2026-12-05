---
title: "itch.io Devlog Guide"
aliases: ["itch.io devlog", "Devlog guide", "Write a devlog"]
tags: ["ember/workflow", "ember/release"]
created: "2026-12-05"
---

# itch.io Devlog Guide

How to write and post a devlog on an Ember game's itch.io page. It
follows on from the [[itch.io Release Guide]]. The worked example is
Scaling Law's devlog #1 ([[Scaling Law — itch.io Page#6. Devlogs]]):
`games/scaling-law/tools/itch-media/devlog-01.html` and `devlog-01-cover.svg`.

## 0. What a devlog produces

| Kind | Where | Committed? |
|---|---|---|
| Post Markdown + form values | `games/<game>/tools/itch-media/devlog-NN.html` | yes |
| Cover source (16:9) | `games/<game>/tools/itch-media/devlog-NN-cover.svg` | yes |
| Cover PNG 1920×1080 | `dist/itch-media/devlog-NN-cover-1920x1080.png` | no |
| Record (date, title, numbers) | the game's page note, section *Devlogs* | yes |

`build-media.sh` renders every `devlog-*-cover.svg` it finds; copy that
loop into another game's script the first time it gets a devlog.

## 1. When to post

- **#1 a day or two after launch**, while the launch spike still brings
  traffic (Scaling Law: ~550 views on launch day, ~200 the day after).
- Then whenever there is something to say: an update shipped, a fix
  players asked for, a milestone (first 1,000 plays), or the next game's launch.
- Every post shows up in the followers' feeds. A post with real news
  is better than a regular schedule with nothing in it.

## 2. Gather before writing

1. **Numbers**: the game's *Analytics* tab on the day: views, browser plays,
   downloads, ratings, collections, comments, 7-day impressions, CTR, and
   the shape of the daily graph (the peak and when it happened). Write the date
   next to them in the page note. Use only numbers you read there, never estimates.
2. **Comments**: read the game page's comments. Each question or request
   becomes a line in the post, and each bug goes in the page note's feedback list.
3. **Making-of facts**: from the code and the vault: line counts, the
   story/content files, the balance bot, a bug found and how. Check
   each one against the code, as for the page copy.
4. **What's next**: only plans the owner has already decided (the vault's
   progress notes). Don't promise dates.

## 3. Structure that worked

1. **Hook**: one bold line with the headline number.
2. **The numbers**: a short list, then a thank-you.
3. **How it was made** (or *What changed*, for an update post): 2–4
   concrete facts, one lesson learned.
4. **What you told us**: quote each comment's point in one line and answer
   it: how to do it now, and whether it is on the list.
5. **What's next**: the next update or the next Ember game.
6. **Call to action**, always last and always included:
   - ⭐ **rate the game 5 stars**: ratings are what help players find it on itch.io;
   - 🔔 **follow [Ember Workspace](https://ember-workspace.itch.io)** to hear about the next release first;
   - a question that invites comments ("Which ending did you get?").

Voice: **first person singular, "I", "my", "me", never "we" / "our" / "us"**.
Ember is made by one person, and the posts say so. Warm, short
paragraphs, a few emoji, the same voice as the replies in the comments.
Name issues, not players.

## 4. Writing the copy

**The devlog body is Markdown, not rich text.** This is the opposite of
the game description ([[itch.io Release Guide#5. Page copy]]): the
*Content* field is a plain textarea (`post[body_format] = markdown`; the
**MD** button is on by default). Write the post in Markdown (`**bold**`,
`*italic*`, `### heading`, `- list`, `[link](url)`), with no tables and
no raw HTML. Pasting rich text loses the formatting.

Keep the Markdown in `devlog-NN.html` inside a `<pre>` block, below the
hint box, and copy it from there as plain text. The file stays `.html`
because the docs guard forbids `.md` outside the vault. The file holds the
text exactly as posted, so it is the record of the post.

Put a yellow `.hint` box at the top of the file with **every form value**
(§5), so whoever posts doesn't have to decide anything.

## 5. The "Post to devlog" form, field by field

| Field | Value |
|---|---|
| Title | `Devlog #N: <hook>`. Number them; the hook carries the news. |
| Post type | **General Update or Announcement** for news, numbers and fixes; **Major Update or Launch** for a big update or the post that announces a new game. *Postmortem* and *Tech Discussion* are long-form posts that itch.io may promote, but only for posts that really are a retrospective or about the tools. itch.io asks updates and announcements not to use them. |
| Attachments | **Images**: 1–2 of the project's screenshots that match the post (never one that spoils an ending). Each *Attach* moves the image up to *Selected Attachments* and reorders the grid. Leave the web zip unattached; the game page already plays it. *Video* if there's a trailer. |
| Content | the Markdown from the `<pre>` block of `devlog-NN.html`, pasted as plain text |
| Tags | lowercase, Enter after each: the game's slug, `devlog`, the post's subject (`launch`, `update`, `bugfix`), the genre, `rust`, `gamedev` |
| Languages | English |
| Original publish date | empty (only for posts moved from another site) |
| Cover image | **16:9, at least 500 px wide**: the `devlog-NN-cover` PNG at 1920×1080. *Upload image* opens the system file picker, so a person picks the file; browser automation can't. Without one, itch.io picks an attachment or a project image. The banner (960×400) is the wrong shape. |
| Comments | ✅ on |
| Visibility | leave **Published** unticked, Save, check the preview, then tick it and Save again |

## 6. The cover image

A hand-written SVG with `viewBox="0 0 1280 720"`, in the game's palette and
font, rendered at 1920×1080 by `build-media.sh`. Make it about the post,
not the game (the game already has a cover): devlog #1 draws the launch-day
views spike with "510 PLAYS" and "and what you told me". Keep the key text in the left/middle;
some feeds crop the edges. Check the PNG by eye.

## 7. After posting

1. Add a row to the game's page note *Devlogs* table: number, date,
   title, copy file, plus the numbers from §2.
2. Answer comments on the devlog like those on the game page.
3. Turn each player request into a vault entry (page note feedback list
   or the game's design note) so the next devlog can say what was done.
4. Fold anything new about the form or what worked into this guide.

## Links

- [[itch.io Release Guide]] · [[itch.io Release Media]] · [[Games MOC]]
