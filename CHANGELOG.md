# Changelog
All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

- - -
## [Unreleased]

### Features

* `--show` now prints a per-hour breakdown of reads and bases sequenced, with a running
  cumulative total. The left (`--to`) column is the value to pass back to `ontime` to
  extract that cumulative subset, so you can pick an hour by a yield target (e.g. the first
  hour reaching 5 Gb) and subset by time. Bases are counted per read (fastx: all reads;
  SAM/BAM: primary alignments only, so secondary/supplementary records do not inflate the
  yield).

- - -
## [0.3.1](https://github.com/mbhall88/ontime/compare/0.3.0...0.3.1) (2024-02-12)


### Bug Fixes

* bam header read error [[#9](https://github.com/mbhall88/ontime/issues/9)] ([fed1ff4](https://github.com/mbhall88/ontime/commit/fed1ff40ada340857d9f8f813e001370f60cffa4))

## [0.3.0](https://github.com/mbhall88/ontime/compare/0.2.3...0.3.0) (2024-02-06)


### Features

* support SAM/BAM [[#6](https://github.com/mbhall88/ontime/issues/6)] ([#7](https://github.com/mbhall88/ontime/issues/7)) ([9112946](https://github.com/mbhall88/ontime/commit/9112946663f671e6a0689183180b510b6ac6644c))

## [0.2.3](https://github.com/mbhall88/ontime/compare/0.2.2...0.2.3) (2023-10-30)


### Miscellaneous Chores

* release 0.2.3 ([58cf876](https://github.com/mbhall88/ontime/commit/58cf876e78ac70442bec32aaf45d74197e98d871))

## [0.2.2](https://github.com/mbhall88/ontime/compare/0.2.1...0.2.2) (2023-10-30)


### Bug Fixes

* handle when wget not available for install ([dc617c1](https://github.com/mbhall88/ontime/commit/dc617c136e65feb5594a375bc28e7e89a35fdf0f))

## [0.2.1](https://github.com/mbhall88/ontime/compare/0.2.0..0.2.1) - 2023-10-30
#### Bug Fixes
- support start time from dorado bam [#2] - ([1404e38](https://github.com/mbhall88/ontime/commit/1404e383a062823f8868fa443c38e28ca34ea0f5)) - [@mbhall88](https://github.com/mbhall88)
#### Build system
- update needletail - ([ee6184e](https://github.com/mbhall88/ontime/commit/ee6184e09b24052709697fc9b35e59fffbd3bebe)) - [@mbhall88](https://github.com/mbhall88)
#### Continuous Integration
- add pre bump hook for cog - ([aa5f8ce](https://github.com/mbhall88/ontime/commit/aa5f8ce5a23a5f4ab51b8db395de7466d8d066cd)) - [@mbhall88](https://github.com/mbhall88)
- add release please - ([966c29e](https://github.com/mbhall88/ontime/commit/966c29ed843054c8fafd22b42f25d496bbea55a3)) - [@mbhall88](https://github.com/mbhall88)
#### Features
- support ztd - ([e91c34d](https://github.com/mbhall88/ontime/commit/e91c34d0e69b6dcbdb097dadbcf0977f05e1d9ea)) - [@mbhall88](https://github.com/mbhall88)
#### Miscellaneous Chores
- **(version)** 0.2.0 - ([71c09c6](https://github.com/mbhall88/ontime/commit/71c09c611330847603697a5f380e719a39e108ac)) - [@mbhall88](https://github.com/mbhall88)
- add separators to changelog - ([a533226](https://github.com/mbhall88/ontime/commit/a533226a003defa7b2599c8b150d1c9a07d78957)) - [@mbhall88](https://github.com/mbhall88)
- add cog config file - ([63b585b](https://github.com/mbhall88/ontime/commit/63b585b5709ace7b72b760c4a27a09912465b771)) - [@mbhall88](https://github.com/mbhall88)
- add explanation about dorado - ([5378de1](https://github.com/mbhall88/ontime/commit/5378de1848d8b78b123a87f2b547c0b70621c3ed)) - [@mbhall88](https://github.com/mbhall88)

- - -

## [0.2.0](https://github.com/mbhall88/ontime/compare/0.1.3..0.2.0) - 2023-10-30
#### Bug Fixes
- support start time from dorado bam [#2] - ([cd60b24](https://github.com/mbhall88/ontime/commit/cd60b242de49f17fb59888a2063900fc8cc842f9)) - [@mbhall88](https://github.com/mbhall88)
#### Build system
- update needletail - ([f8b1755](https://github.com/mbhall88/ontime/commit/f8b1755d4a1e6794db1e17c5549deaaba491c5e3)) - [@mbhall88](https://github.com/mbhall88)
#### Continuous Integration
- add release please - ([0b8e3ff](https://github.com/mbhall88/ontime/commit/0b8e3ff0ae59a226cfce35e5ae26d0f25bc0894a)) - [@mbhall88](https://github.com/mbhall88)
#### Features
- support ztd - ([40e85ee](https://github.com/mbhall88/ontime/commit/40e85ee59d150977a7419bad00cbd20945cef981)) - [@mbhall88](https://github.com/mbhall88)
#### Miscellaneous Chores
- add separators to changelog - ([8f3dc8c](https://github.com/mbhall88/ontime/commit/8f3dc8c7ca57f2e9c9abd3543b4e991e98e7fffa)) - [@mbhall88](https://github.com/mbhall88)
- add cog config file - ([60d0487](https://github.com/mbhall88/ontime/commit/60d04879105b474af35dc05afecddee90566ec29)) - [@mbhall88](https://github.com/mbhall88)
- add explanation about dorado - ([30990e7](https://github.com/mbhall88/ontime/commit/30990e745d5454ee0993360ec26da7c27648ed69)) - [@mbhall88](https://github.com/mbhall88)
- Update README.md - ([680ffb2](https://github.com/mbhall88/ontime/commit/680ffb2fb371211c123d346ee7207c5a13dd5ea0)) - [@mbhall88](https://github.com/mbhall88)
- update readme - ([dc4e987](https://github.com/mbhall88/ontime/commit/dc4e987be3f6d708fc7802ddf19ec5a04f82f789)) - [@mbhall88](https://github.com/mbhall88)
- Update README.md - ([425b259](https://github.com/mbhall88/ontime/commit/425b25991726a2a60fe86927fed50c0bc491b5a6)) - [@mbhall88](https://github.com/mbhall88)

- - -


## [0.1.3]

- Fix release Actions issue

- - -

## [0.1.2]

- Forgot to bump version in 0.1.1

- - -

## [0.1.1]

- Release with CHNAGELOG to fix distribution issues

[unreleased]: https://github.com/mbhall88/ontime/compare/0.1.3...HEAD
[0.1.3]: https://github.com/mbhall88/ontime/compare/0.1.2...0.1.3
[0.1.2]: https://github.com/mbhall88/ontime/compare/0.1.1...0.1.2
[0.1.1]: https://github.com/mbhall88/ontime/compare/0.1.0...0.1.1
