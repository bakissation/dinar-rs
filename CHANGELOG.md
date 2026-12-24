# Changelog

## 0.2.0, not released

- `Dinar::in_words` says an amount in French or in Arabic.
- `Format` has a `group`, the sign between thousands. **Breaking**: a `Format` written with all its fields needs
  the new one, or `..Format::default()`. The default writes what 0.1.0 wrote.
- `Dinar::parse` reads `،`, the comma of an Arabic keyboard, as a comma.

## 0.1.0

- The amount, its arithmetic, its shares, its text in French and in Arabic.
