---
title: ReelSluice
layout: default
---

{% capture guide %}{% include_relative README.md %}{% endcapture %}
{{ guide | replace: "(README.zh-Hans.md)", "(README.zh-Hans.html)" | replace: "(README.zh-Hant.md)", "(README.zh-Hant.html)" | replace: "(docs/quickstart.md)", "(docs/quickstart.html)" | replace: "(docs/architecture.md)", "(docs/architecture.html)" | replace: "(docs/content-manifest.md)", "(docs/content-manifest.html)" | replace: "(desktop/README.md)", "(https://github.com/wchklaus97/reelsluice/blob/main/desktop/README.md)" | replace: "(CONTRIBUTING.md)", "(https://github.com/wchklaus97/reelsluice/blob/main/CONTRIBUTING.md)" | replace: "(SECURITY.md)", "(https://github.com/wchklaus97/reelsluice/blob/main/SECURITY.md)" | replace: "(CHANGELOG.md)", "(https://github.com/wchklaus97/reelsluice/blob/main/CHANGELOG.md)" | replace: "(LICENSE)", "(https://github.com/wchklaus97/reelsluice/blob/main/LICENSE)" }}
