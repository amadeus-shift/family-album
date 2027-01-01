# Translating Leporello

Leporello is a photo album for families: everybody puts in pictures, and the originals travel encrypted from device to device. There is no cloud and no account.

`source.tsv` has one line per text: `key<TAB>English`. A language is a file `<code>.txt` with the same keys: `key<TAB>translation`. `build.py` checks it and writes what the apps read.

- **Tone:** warm, short, simple. Talk to the person the way the apps on a phone in that language do; use the informal address where that is normal among family.
- Buttons and titles must stay short. Use the words Android and GNOME use in that language (Settings, Notifications, Bin, Share …).
- "Family" is the group that shares an album, "admin" and "head admin" are roles in it, "album" is a photo album, "take off this phone" frees space while the family keeps the pictures, "original" is the unchanged file.
- Keep every placeholder exactly: `%1$s`, `%2$d`, `%d`, `{}`, `{0}`. Order may change for `%1$s` and `{0}`, but not for a plain `{}` that occurs twice.
- Keep «Leporello», `PDF`, `A4`, `QR`, `\n`, `GNOME`, `Android` and `Volla Cloud`. Use the quotation marks of the language.
- No tabs inside a text, no empty lines, no comments, no escaping with backslashes.
- **Plurals:** keys like `p_pictures.one` and `p_pictures.other`. Write one line for each form your language has, in the order of the list `FORMS` in `build.py` (without an entry there: `one` and `other`); leave out forms it does not have. In `one`, `two` and `zero` the number may be written as a word or left out if that is natural and the form is used for that single number only. In all other forms, and always in languages where `one` also covers 21 or 0, keep the number.
