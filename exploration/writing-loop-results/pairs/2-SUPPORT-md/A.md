# Support

**Issues are welcome. Features are the maintainer's call.**

Open an issue and pick one of three templates. This is one person's project: no company behind it, no support contract, and no service level.

## Open an issue

Three templates, one queue. Each asks for what it needs, and each is labelled on arrival.

| | template | what it is for |
|---|---|---|
| **Bug** | [open a bug report](https://github.com/caprion/stride/issues/new?template=1-bug_report.yml) | Something did not do what it should have. |
| **Feedback** | [give feedback](https://github.com/caprion/stride/issues/new?template=2-feedback.yml) | What works, what does not, and what it should have said instead. |
| **Request** | [make a request](https://github.com/caprion/stride/issues/new?template=3-feature_request.yml) | Something you want the app to do. |

Check the plan first. The design is specified in [PLAN.md](PLAN.md) and its approved amendments. The [current media gallery](docs/media/README.md) shows the implemented screens, and `docs/plan.html` preserves the original design. Then search the issues, including closed ones.

Put the version, the platform, the steps and the expected result in the report. The version and the platform are asked for because they are usually the cause.

## What you can expect

- **Bugs will be looked at.** A reproducible report — what you did, what you expected, what happened, and the version — will get a response.
- **A clear answer about the roadmap.** If a feature is planned, it is in [PLAN.md](PLAN.md). If it is not, the answer is "not planned", and that is a complete answer.
- **Credit.** Contributors are credited in the repository history, and in the release notes where a change is user-visible.

## What you cannot expect

- **A response time.** There is no SLA and no on-call. A report may sit for weeks; that is not neglect, it is one person.
- **Features on request.** "I would use this if it did X" is welcome as an idea and will usually be declined as a request.
- **A larger scope.** The scope is set in [PLAN.md](PLAN.md) and kept small on purpose. Android is the primary release target, and desktop hosts the same responsive UI.
- **A managed hosting or account service.** None is provided. The current browser app needs its local Rust host; no standalone PWA is delivered by this release.
- **Commercial support.** The licence is AGPL-3.0; if you need something the project does not do, you are welcome to build it yourself.

## Before you attach anything

Real routes, health records, credentials, backups and database files do not belong in a public tracker. Use a synthetic example or a redacted description.

## Report a security problem privately

Do not open a public issue. Use [private vulnerability reporting](SECURITY.md#reporting-a-vulnerability).

## Linking a report from the app

The template names and the field ids are public and stable. A link from inside the app can open one of them directly and pre-fill what the app already knows:

```
https://github.com/caprion/stride/issues/new?template=2-feedback.yml&version=1.0.0&area=Phone%20app%20(Android)
```

`area`, `version` and `kind` are the ids a report can be pre-filled with. `area` matches the label of the option exactly, so the spaces are encoded. The app knows its version and the area it is running in. A report that starts in the app arrives with both facts already filled in.
