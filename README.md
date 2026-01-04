# LAiTS

**LAiTS** (Lightweight AI ATS) is a **local-first, privacy-preserving Applicant Tracking System** designed for teams that cannot — or do not want to — send candidate data to the cloud.

LAiTS runs **entirely on your machine** and provides **deterministic, explainable candidate evaluation**, with optional AI components that are transparent, replaceable, and fully auditable.

> No SaaS.  
> No hidden models.  
> No third-party data processing.

---

## ✨ Key Principles

- **Local-first by design**  
  All parsing, analysis, and scoring happens on your computer or on-prem infrastructure.

- **Explainable, not magical**  
  Every score can be traced back to concrete evidence in the resume.

- **Privacy & compliance friendly**  
  No external APIs, no silent data transfer, no vendor lock-in.

- **Lightweight & efficient**  
  Optimized for fast, deterministic processing. AI is used where it adds value — not everywhere.

- **Extensible platform**  
  Parsing, analysis, and scoring are modular and can be replaced or extended.

---

## 🧩 What LAiTS Is (and Is Not)

### LAiTS **is**
- A **local ATS engine**
- A **platform for deterministic + ML-assisted resume analysis**
- A **tool for privacy-sensitive environments** (EU, enterprise, regulated domains)
- An **open-source foundation** for custom hiring logic

### LAiTS **is NOT**
- A cloud SaaS
- A black-box AI recruiter
- A replacement for human decision-making

---

## 🏗️ Architecture Overview

LAiTS is built as a modular pipeline:
Ingest → Parse → Extract → Score → Explain

Each stage operates on well-defined **internal representations (IR)** and can be replaced or extended without rewriting the system.

### Core concepts:
- **DocumentIR** — normalized representation of resumes and documents
- **ProfileIR** — logical candidate structure (experience, education, skills)
- **SignalsIR** — extracted features with evidence spans
- **ScoreIR** — final scores with explanations

AI models (if used) are treated as **data artifacts**, not opaque services.

---

## 🧠 AI Philosophy

LAiTS uses AI **only where it improves signal quality**, not as a replacement for logic.

- AI models are:
  - optional
  - local
  - replaceable
  - versioned
- Models are integrated via **explicit interfaces** (e.g. ONNX)
- Scoring logic remains **transparent and reproducible**

> AI without explainability is just noise.

---

## 🔐 Privacy & Trust

- No network access required
- No telemetry
- No hidden uploads
- Deterministic execution
- Full audit trail of scoring decisions

LAiTS is designed so that **legal, security, and engineering teams can all say “yes”**.

---

## 🚧 Project Status

**Current stage:** early development (v0.0.x)

Planned milestones:
- [ ] Core pipeline & IR definitions
- [ ] CLI runner
- [ ] Text-based resume ingestion
- [ ] Skill taxonomy & rule-based scoring
- [ ] Explainability reports
- [ ] ML-ready extension points

This project is under active design and development.

---

## 🛠️ Tech Stack

- **Language:** Rust
- **Execution:** Local / on-prem
- **Serialization:** Serde (JSON / YAML)
- **AI runtime:** optional ONNX (planned)
- **Storage:** local (SQLite / filesystem)

---

## 🎯 Who Is LAiTS For?

- Companies with **strict data protection requirements**
- Teams that need **auditable hiring decisions**
- Engineers who want **control over their tooling**
- Organizations tired of opaque ATS systems

---

## 📜 License

Open-source (license to be defined).

---

## 🤝 Contributing

LAiTS is built with extensibility in mind.  
Contributions are welcome — especially around:

- document parsing
- skill taxonomies
- scoring strategies
- explainability
- performance

Details will follow as the core stabilizes.

---

## 🧭 Vision

LAiTS aims to become:

> **The reference implementation of a local, explainable, privacy-first ATS platform.**

If hiring decisions matter — they should be understandable.
