# AHT POS

AHT POS is an independent, Egypt-focused derivative of the open-source DZBuild POS project. It is being adapted for Egyptian shops and businesses.

> **Migration status: in progress.** The current development branch includes AHT POS application branding, Egyptian phone-number normalization, Egyptian governorate selectors, EGP display formatting, and the Cairo time zone. Egyptian tax rules, tax identifiers, official invoice requirements, e-invoicing, and the country regulatory data pack are **not yet localized or validated**. Do not use this branch for official tax reporting or production accounting until that work is complete.

## Project principles

- Preserve the upstream offline-first POS, inventory, sales, purchasing, cash management, and LAN capabilities wherever possible.
- Keep the existing SQLite data model and transactional business logic unless a change is required.
- Make country-specific rules explicit and testable rather than hiding them in UI-only checks.
- Keep the original GPL notices and upstream attribution.

## License and attribution

AHT POS is distributed under **GPL-3.0-or-later**. It is an independent derivative of DZBuild POS and is not affiliated with, endorsed by, or supported by DZBuild. The DZBuild name and logo remain their respective owner's trademarks. See [LICENSE](LICENSE) and [TRADEMARKS.md](TRADEMARKS.md).

## Repository

- Source: https://github.com/secretzoneoffical-collab/aht-pos
- Releases: https://github.com/secretzoneoffical-collab/aht-pos/releases

The release and update service is not configured yet. Builds from this branch are development builds.
