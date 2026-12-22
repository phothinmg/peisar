# Introduction

**Peisar** is a Markdown parser and HTML renderer engineered in Rust, with a Node.js API exposed through N-API. It targets CommonMark and GitHub Flavored Markdown (GFM), and offers extension hooks for parsing, AST visitors, and post-render HTML transforms.

- CommonMark blocks and inlines, including HTML and reference links
- GFM tables, strikethrough, task lists, and autolinks
- HTML fragment output, optional heading IDs, and file-name metadata
- Parser hooks, AST visitors, and post-render HTML hooks through `document.use()`
- Native Node.js addon with a Rust implementation

## Get started

- [Install Peisar](install.md)
- [Quick Start](quick-start.md)
- [Node.js guides](docs/nodejs/README.md)
- [Rust guides](docs/rust/README.md)
- [API references](docs/nodejs/apis.md)

## Contributing

Contributions are what make the open-source community such an amazing place to learn, inspire, and create. **Any contributions you make are greatly appreciated!**

Whether you're fixing a typo, improving documentation, reporting a bug, or proposing a new feature, we'd love your help. 

1. Check out our [Contributing Guidelines](https://github.com/phothinmg/peisar/blob/main/CONTRIBUTING.md) for setup instructions and style rules.
2. Browse our [open issues](https://github.com/phothinmg/peisar/issues) — look for the **`good first issue`** label if you're new to the project.
3. Fork the repo, create your branch, and open a Pull Request!

Not sure where to start? Feel free to open a [Discussion](https://github.com/phothinmg/peisar/discussions) or ask a question on an issue. We're happy to help!


## License

Except as otherwise noted, the content of this documentation is licensed under the 
[CC BY 4.0][cc-by-4] and source code  are licensed under the
[Apache-2.0][license]

[license]: https://github.com/phothinmg/peisar/blob/main/LICENSE
[ptm]: https://github.com/phothinmg
[cc-by-4]:https://creativecommons.org/licenses/by/4.0/