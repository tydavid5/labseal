# Winner UI study for Labseal v3

Date: Dec 17, 2026. Request: 5 said better color, but look at UI designs and frames used by people who have won multiple hackathons. Palette kept, frame rebuilt from evidence.

Method and honesty limit: artefacts were opened as page text, headings, captions, links and image labels. Rendered pixel layout, exact spacing, radius, sticky behaviour and type scale were mostly not verifiable from text extraction. Where a project describes its own visual system, that is marked seen. Everything else visual is marked inferred. Patterns only. No winner design, logo, text or asset was copied.

## Artefacts opened

| Project and builder | Source | Seen | Demo state |
|-|-|-|-|
| WalletSheets, Fabian Ferno | https://www.fabianferno.com/projects/walletsheets and https://github.com/fabianferno/WalletSheets | Problem then product in one move, familiar sheet becomes wallet, create and share to start, sponsor roles named by job, prize proof at close. README has sponsor by sponsor line of code links and numbered approval steps. | Live landing returned no extractable text, not proven dead, not visually verified. |
| Atlas, Fabian Ferno | https://ethglobal.com/showcase/atlas-pmtqo and https://thegraph.com/blog/ethglobal-lisbon-2026-winners/ | Product first, contrast line, pipeline diagram with caption, representative run strip with counts time and cost, three tier visual scale where depth encodes agency, autonomous state always shows policy strip, kill switch and log. Dense checkable proof, explicit not built list. | Showcase and sponsor writeup, no live demo opened. |
| Binder, Gabriel Antony Xaviour and Fabian Ferno | https://ethglobal.com/showcase/binder-9h864 | User journey in order, sponsor tech appears inside journey at moment it acts, not logo wall first. | Showcase only, no demo or repo found. |
| Franky Agents, Gabriel Antony Xaviour | https://app.akindo.io/communities/LaVavZ0ZoUrXxKgz/products/4eapr3BMRuEmvMmr | Pitch link, one sentence, numbered problem list, sponsor standards one per line with job each. | Demo domain failed, repo 404, closed source. Dead or gated. |
| EQLTY, Julio Cruz | https://ethglobal.com/showcase/eqlty-smqdg | Objective, budget, four named roles in sequence, three guardrail properties, proof numbers inside story, sponsor section titled by function with artefact per sponsor, closing safety boundary. | Showcase only. |
| Stream Vaults, Julio Cruz | https://ethglobal.com/showcase/stream-vaults-m9qz5 | Named fear and bounded promise, three part frame Stream Execute Control, kill switches listed in control paragraph. | Showcase only. |
| DispatchAI, Bill Zhang team | https://dispatchai.art3m1s.me/ and https://devpost.com/software/dispatch-ai | Promise, proof strip with numbers, numbered chapters, problem numbers, artefact video before architecture, architecture by job per service, sponsor measured before and after, read only seeded console replica labelled, honest limits chapter, traceable source list. Devpost gallery captioned in story order, six cell proof strip, without versus with table. | Live console login gated, read only replica solves judge access. |
| HealthifAI, Pratyay Banerjee | https://devpost.com/software/healthifai | Track first, pain themes, design process section, sponsor sections naming exact use, labelled screenshot pairs in DEV version. | Live demo dead, network error Dec 17 2026. |
| Binoculearn.ai, Pratyay Banerjee | https://devpost.com/software/binoculearn | Specific problem story with place and number, mechanism insight, before and after auth screenshot pairs, old versus new pairs, sponsor sections by job. | Demo 503, credentials revoked note. Dead. |
| Ziro, Pratyay Banerjee | https://devpost.com/software/ziro | Problem, quoted source, explicit not this framing, step list by role, architecture images interleaved. | Showcase only. |
| Transport Chain, Chris Buonocore | https://devpost.com/software/transport-chain | One line definition, prizes and deployments with addresses up top, sponsor by job, receipt page linking transaction. | Kovan link unverified, retired testnet, archival. |
| Wolfy, Eman Herawy team | https://github.com/vm06007/metawolf and https://medium.com/@emanherawy/building-with-chainlink-cre-lessons-from-developing-a-decentralized-x402-payment-facilitator-abac7ab716a2 | One sentence definition, grouped features, deployed contract addresses, sponsor feature load bearing, awards by sponsor, problem, goal, architecture, hard lessons and limits. | Repo and writeup, direct showcase not verified. |
| LensMint, Mohit Bhat | https://ethglobal.com/showcase/lensmint-web3-camera-yzu6m and https://dev.to/mbcse/building-a-web3-camera-that-proves-photos-are-real-powered-by-gemini-cli-465j | Product definition, labelled bands Problem Solution How It Works Proof Architecture Limits, sponsor tech load bearing in flow, demo links before detail, grouped captioned images by view and task. | Showcase and build post. |
| Paybot, ETHGlobal finalist | https://ethglobal.com/showcase/paybot-q7grd | Exact click flow in opening, contracts and partner tech named later, dense paragraphs, weak scan path. | Showcase only. |
| KROMA, Devpost winner | https://devpost.com/software/kroma-know-your-colors-si06vr and https://kroma-aidrationbreak.vercel.app/ | Population number, quoted problem, sponsor as missing sense, before and after self check with worse result published, route table mapping step to sponsor endpoint, no account on purpose so judge does not land empty, live first screen is numbered start path with Start here and Not yet states. | Live demo opened, no login gate seen. |

## Pattern table

| Pattern | Winner example | Apply to Labseal |
|-|-|-|
| First screen four beats: fear, product sentence, proof numbers, next click | WalletSheets, Atlas, EQLTY, Stream Vaults, DispatchAI | Yes. Hero left: fear headline, problem sentence, product line, two clicks. Proof strip directly under hero. |
| Familiar surface as frame, frame is explanation | WalletSheets sheet, Atlas mini app card | Yes. Specimen result card inside a browser frame, receipt hash, result hash, freshness and release state visible at once. |
| State visible as strip or scale, guardrail always on card | Atlas policy strip and kill switch, Stream Vaults control list, EQLTY role sequence | Yes. Policy strip on hero frame: amount, assigned lab, release rule, duplicate rule. Journey stamps show state. |
| Numbered chapters and start here path | DispatchAI chapters, KROMA start path, LensMint labelled bands | Yes. Sticky nav, Start here table, sections numbered 01 to 06. |
| Proof strip with checkable numbers, not adjectives | DispatchAI six cell strip, Atlas run strip, Mohit stat strip | Yes. Live stats ledger frame plus 31 transaction proof table. |
| Artefact before architecture | DispatchAI video before system, LensMint demo links early | Yes. Cheat test before architecture section. |
| Architecture by job, sponsor named with artefact | WalletSheets line of code, DispatchAI layer table, KROMA route table, Wolfy sponsor job | Yes. Architecture frame plus table: step, Soroban job, proof a judge can open. |
| Captioned frames in story order | DispatchAI gallery captions, LensMint grouped captions, Binoculearn labelled pairs | Yes. Figure captions under hero frame, cheat pair and architecture frame saying what to look at. |
| Before and after, refusal published proudly | KROMA worse result, Binoculearn old versus new, Atlas breach and control runs | Yes. Fresh result released beside same result refused, same hash visible. |
| Read only seeded preview, no wallet first | DispatchAI replica, KROMA no account | Yes. Simulated cheat panel labelled, live read no wallet, stated in start here. |
| Not this framing ruling out crowded neighbour | Ziro, Atlas mini app is not dashboard | Yes. Not a lab data platform, not a payment app, one guardrail sentence. |
| Honest limits and sources as closing chapters | DispatchAI limits and sources, Wolfy lessons, Atlas not built list | Yes. Limits section kept, footer proof links. |
| Raw address dump up top | Transport Chain | No. Contract sits in proof strip with label and explorer link, after problem. |
| Emoji headings and long repeated copy | HealthifAI, Binoculearn | No. Short bands, one claim per frame. |
| Dense paragraph showcase | Paybot, JetLagged thin bullets | No. Tables, strips, captions, numbered steps. |

## Inferred, not seen

Typography scale, border radius, spacing rhythm and sticky nav treatment were not verified from rendered winner pages in this pass, except Atlas tier depth and rim description. Labseal v3 uses a consistent frame system, thin borders, small radius on browser frame, cut corners on specimen labels, mono for hashes, as a design choice, not claimed as winner precedent.
