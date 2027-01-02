# Changelog

Notable changes to the `envpipe` command are documented in this changelog.\
The `envpipe` command adheres to the [semantic versioning] specification.

## [0.3.0](https://github.com/unfunco/envpipe/compare/v0.2.0...v0.3.0) (2027-01-02)


### 🎉 New features

* Add --version flag ([#20](https://github.com/unfunco/envpipe/issues/20)) ([c87ca40](https://github.com/unfunco/envpipe/commit/c87ca40c9d3904c2ea2dc96064ac98cec985326b))
* Add base64 filter ([#24](https://github.com/unfunco/envpipe/issues/24)) ([db6c9b6](https://github.com/unfunco/envpipe/commit/db6c9b6c50d605001ff4fd81775cdbb2f66f5357))
* Add required filter ([#22](https://github.com/unfunco/envpipe/issues/22)) ([0410c66](https://github.com/unfunco/envpipe/commit/0410c66e209be9caa31b93fa591c0be51dce2459))
* Reject unknown filters ([#23](https://github.com/unfunco/envpipe/issues/23)) ([ae746c3](https://github.com/unfunco/envpipe/commit/ae746c3845db03e583bb50410c75104953ded64c))
* Rename case filters to upper and lower ([#26](https://github.com/unfunco/envpipe/issues/26)) ([7468c51](https://github.com/unfunco/envpipe/commit/7468c51b07b7d65ecaab11ce9e9a9997b40f23bc))


### 🐛 Bug fixes

* Print nothing when expansion fails ([#25](https://github.com/unfunco/envpipe/issues/25)) ([230578d](https://github.com/unfunco/envpipe/commit/230578d9e08a3ab6c4ac3928be5c072880967c88))


### 📚 Documentation

* Document filters and improve the README example ([#27](https://github.com/unfunco/envpipe/issues/27)) ([89e8aa9](https://github.com/unfunco/envpipe/commit/89e8aa9bcdbe992713e01b5f917daece79a8b725))

## [0.2.0](https://github.com/unfunco/envpipe/compare/v0.1.0...v0.2.0) (2027-01-01)


### 🎉 New features

* Add initial support for filters ([#1](https://github.com/unfunco/envpipe/issues/1)) ([c2d3b8c](https://github.com/unfunco/envpipe/commit/c2d3b8c0da6bec9621e6f2b5e2e8f4d554abd140))
* Stream input and support escaped placeholders ([#18](https://github.com/unfunco/envpipe/issues/18)) ([d90c7f1](https://github.com/unfunco/envpipe/commit/d90c7f125c595191ba372425d9a7da8654939f12))


### ⚙️ Continuous integration

* Add PR labelling and Dependabot ([#4](https://github.com/unfunco/envpipe/issues/4)) ([2d65de0](https://github.com/unfunco/envpipe/commit/2d65de00a42d61de16d4bf30100aa1f8052d758a))
* Label PRs on pull_request instead of pull_request_target ([#12](https://github.com/unfunco/envpipe/issues/12)) ([56513b9](https://github.com/unfunco/envpipe/commit/56513b9fbd28ca49373a17cd16d7333b48f872ff))
* Lock GitHub Actions workflow dependencies ([#3](https://github.com/unfunco/envpipe/issues/3)) ([323d06b](https://github.com/unfunco/envpipe/commit/323d06b7107b2dccda76031da3dd28ad0db4c992))
* Pin GitHub Actions jobs to Ubuntu 26.04 ([#2](https://github.com/unfunco/envpipe/issues/2)) ([8a84a6a](https://github.com/unfunco/envpipe/commit/8a84a6a18bef300a62543c4fe6989cd07e289944))
* Standardise Dependabot configuration ([#14](https://github.com/unfunco/envpipe/issues/14)) ([99f5a42](https://github.com/unfunco/envpipe/commit/99f5a425eadab630167a737c9a4db269648cad49))


### 🧹 Miscellaneous

* Adopt Meta v0.4.1 workflows ([#9](https://github.com/unfunco/envpipe/issues/9)) ([96f77d7](https://github.com/unfunco/envpipe/commit/96f77d742e8045fbeef80322f51073412c18e480))
* Bump actions/checkout from 3.7.0 to 7.0.1 ([#7](https://github.com/unfunco/envpipe/issues/7)) ([1bb13a5](https://github.com/unfunco/envpipe/commit/1bb13a51de3865772198955b91a8d22699b6d245))
* Bump lazy_static from 1.4.0 to 1.5.1 ([#8](https://github.com/unfunco/envpipe/issues/8)) ([3d21994](https://github.com/unfunco/envpipe/commit/3d219942e7df23fe392a4bb03566345ba16ea15d))
* Bump regex from 1.13.1 to 1.13.2 ([#11](https://github.com/unfunco/envpipe/issues/11)) ([ba4d6f9](https://github.com/unfunco/envpipe/commit/ba4d6f915810d1e46c4197e9318f2f80ea099984))
* Bump regex from 1.8.1 to 1.13.1 ([#6](https://github.com/unfunco/envpipe/issues/6)) ([5027bae](https://github.com/unfunco/envpipe/commit/5027bae8ee7a141cbef91845e08190178eb08eb4))
* Bump softprops/action-gh-release from 1 to 2 ([#5](https://github.com/unfunco/envpipe/issues/5)) ([51c0a75](https://github.com/unfunco/envpipe/commit/51c0a750b9bf9dac925f2d566c8671f2e3e71bdc))
* Bump softprops/action-gh-release from 2 to 3 ([#10](https://github.com/unfunco/envpipe/issues/10)) ([0f9541c](https://github.com/unfunco/envpipe/commit/0f9541cb85d15ed6e69ccfba887eaeca40112c44))
* Modernise Rust toolchain and workflows ([#16](https://github.com/unfunco/envpipe/issues/16)) ([e46e002](https://github.com/unfunco/envpipe/commit/e46e00292337e279c055324b2e86ccae56488aea))
* Relicense envpipe under MIT ([#19](https://github.com/unfunco/envpipe/issues/19)) ([fa3dcbd](https://github.com/unfunco/envpipe/commit/fa3dcbd3d8c2a7d5e22462e4bef8370ebc5c80db))
* Rename envsub to envpipe ([#15](https://github.com/unfunco/envpipe/issues/15)) ([61ba1be](https://github.com/unfunco/envpipe/commit/61ba1beafae7a688a7b9c1fc9f0c6328d842febb))
* Upgrade unfunco/meta workflows to v0.4.2 ([#13](https://github.com/unfunco/envpipe/issues/13)) ([0bd6790](https://github.com/unfunco/envpipe/commit/0bd6790e92c2455a2d0e6184662bdfededcac5aa))

## [0.1.0] – 2023-04-12

- Initial release

[0.1.0]: https://github.com/unfunco/envpipe/releases/tag/v0.1.0
[semantic versioning]: https://semver.org
