# Kolhapur Vachan Baithak — Rust starter

Bilingual (English/Marathi) starter project for the 100 Pages Challenge.

## Current status — important
This is a **starter scaffold, not a production-ready app**. The Rust API compiles as an initial Axum service, but OTP delivery, persistent registration, secure OTP verification, daily-entry persistence, admin review, and Google Sheets sync are intentionally not implemented yet. The UI form is a visual bilingual prototype and currently displays a setup notice instead of sending an OTP. Do not publish this build for real participant registration.

## Stack
- Rust + Axum API
- PostgreSQL schema (migration included)
- Bilingual English/Marathi mobile-first frontend
- Photo background and logo assets (add your supplied files as described below)

## Add the supplied images
Copy the uploaded community group photo into `frontend/community-background.jpg`.
Copy the uploaded logo into `frontend/logo.jpeg`.
The HTML references these exact paths.

## Local development
1. Install Rust and PostgreSQL.
2. Create a database and apply `migrations/001_initial.sql`.
3. Copy `.env.example` to `.env` and set `DATABASE_URL`.
4. Run `cargo run`.
5. Open `http://127.0.0.1:3000`.

## Before production
Implement and test:
1. Email OTP via a transactional email provider and SMS OTP via an SMS gateway.
2. Cryptographically secure OTP generation, salted/hash storage, 5-minute expiry, attempt limits, resend throttling, and generic responses to prevent account enumeration.
3. Verified-contact registration and session/authentication.
4. Server-side Asia/Kolkata date validation, one entry per participant per day, no edits/backdating, and immutable submission timestamps.
5. Review flags (e.g. unusually high daily totals and exactly 100 pages on 31 Dec) without automatic disqualification.
6. Cumulative progress, admin review interface, privacy controls, and Google Sheets export/sync.
7. HTTPS, secrets management, rate limiting, backups, logging, and tests.

Challenge dates: 30 November–31 December 2026; final gathering: 1 January 2027.
