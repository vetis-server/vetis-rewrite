# vetis-rewrite

[![Crates.io downloads](https://img.shields.io/crates/d/vetis-rewrite)](https://crates.io/crates/vetis-rewrite) [![crates.io](https://img.shields.io/crates/v/vetis-rewrite?style=flat-square)](https://crates.io/crates/vetis-rewrite) [![Build Status](https://github.com/vetis-server/vetis-rewrite/actions/workflows/rust.yml/badge.svg?event=push)](https://github.com/vetis-server/vetis-rewrite/actions/workflows/rust.yml) ![Crates.io MSRV](https://img.shields.io/crates/msrv/vetis-rewrite) [![Documentation](https://docs.rs/vetis-rewrite/badge.svg)](https://docs.rs/vetis-rewrite/latest/vetis-rewrite) [![MIT licensed](https://img.shields.io/badge/license-MIT-blue.svg)](https://github.com/vetis-server/vetis-rewrite/blob/main/LICENSE.md)  [![codecov](https://codecov.io/gh/vetis-server/vetis-rewrite/graph/badge.svg?token=T0HSBAPVSI)](https://codecov.io/gh/vetis-server/vetis-rewrite)

vetis-rewrite adds diffent rewrite types for your host path, choose the most appropriate one for your usecase!

## Available rewrite hooks

- query
- path_regex
- replace
- req_headers
- res_headers
- strip

## Installation

Add this to your `Cargo.toml`:

```toml
[dependencies]
vetis-rewrite = "0.1.0"
```

## Configuration

Below you can find instruction on how to configure many auth options availble
on vetis.

### path_regex

#### Using API

```rust,ignore
use vetis_rewrite::regex::PathRegexRewriteHookConfig;

let config = PathRegexRewriteHookConfig::builder()
    .matcher(
        PathMatcherConfig::builder()
            .add_path("/hello/world*")
            .build()
            .unwrap(),
    )
    .target("/(hello*)/(world*)")
    .replacement("/(hello*)/(world*)")
    .build()?;
```

#### vetis.yaml

```yaml
name: "path_regex_rewrite"
matcher:
  type: "path"
  paths:
    - "/hello/world*"
target: "/(hello*)/(world*)"
replacement: "/$2/$1"
```

#### Configuration Options

- **matcher**: If set, this hook will be only called if request meet the criteria defined by him, otherwise, all requests will call this hook (optional)
- **target**: Allow specifify on which uri components regex will match on
- **replacement**: Allow provide a new uri component based on capture groups

### header_rewrite

#### Using API

```rust,ignore
use vetis_rewrite::{action::{HeaderAction, RewriteAction}, header::HeaderRewriteHookConfig};

let action = HeaderAction::builder()
    .action(RewriteAction::Add)
    .name("Content-Type")
    .value("application/json")
    .build();

let config = HeaderRewriteHookConfig::builder()
    .matcher(
        PathMatcherConfig::builder()
            .add_path("/hello/world*")
            .build()
            .unwrap(),
    )
    .add_action(action)
    .build()?;
```

#### vetis.yaml

```yaml
name: "header_rewrite"
matcher:
  type: "path"
  paths:
    - "/hello/world*"
actions:
  action: "add"
  name: "Content-Type"
  value: "application/json"
```

#### Configuration Options

- **matcher**: If set, this hook will be only called if request meet the criteria defined by him, otherwise, all requests will call this hook (optional)
- **actions**: Set the actions to perform by this hook

##### Header actions

###### Set

- **name**: Name of field to set
- **value**: Value to set to field, this will overwrite any value previously set

###### Add

- **name**: Name of field to add
- **value**: Value to set to field

###### Delete

- **name**: Name of field to delete

###### Replace

- **name**: Name of field to delete
- **value**: Value to search for
- **replacement**: Field value replacement

### query

#### Using API

```rust,ignore
use vetis_rewrite::{action::{QueryAction, RewriteAction}, query::QueryRewriteHookConfig};

let action = HeaderAction::builder()
    .action(RewriteAction::Add)
    .name("Content-Type")
    .value("application/json")
    .build();

let config = QueryRewriteHookConfig::builder()
    .matcher(
        PathMatcherConfig::builder()
            .add_path("/hello/world*")
            .build()
            .unwrap(),
    )
    .add_action(action)
    .build()?;
```

#### vetis.yaml

```yaml
name: "query_rewrite"
matcher:
  type: "path"
  paths:
    - "/hello/world*"
actions:
  action: "add"
  name: "q"
  value: "Brazil"
```

#### Configuration Options

- **actions**: Set the actions to perform by this hook

##### Header actions

###### Set

- **name**: Name of field to set
- **value**: Value to set to field, this will overwrite any value previously set

###### Add

- **name**: Name of field to add
- **value**: Value to set to field

###### Delete

- **name**: Name of field to delete

###### Replace

- **name**: Name of field to delete
- **value**: Value to search for
- **replacement**: Field value replacement

### res_header

#### Using API

```rust,ignore
use vetis_rewrite::{
    action::{HeaderAction, RewriteAction},
    res_header::ResponseHeaderRewriteHookConfig,
};

let action = HeaderAction::builder()
    .action(RewriteAction::Set)
    .name("Content-Type")
    .value("application/json")
    .build()?;

let config = ResponseHeaderRewriteHookConfig::builder()
    .matcher(
        PathMatcherConfig::builder()
            .add_path("/hello/world*")
            .build()
            .unwrap(),
    )
    .add_action(action)
    .build()?;
```

#### vetis.yaml

```yaml
name: "res_header_rewrite"
matcher:
  type: "path"
  paths:
    - "/hello/world*"
actions:
  - action: "set"
    name: "Content-Type"
    value: "application/json"
```

#### Configuration Options

- **matcher**: If set, this hook will be only called if request meet the criteria defined by him, otherwise, all requests will call this hook (optional)
- **actions**: Set the actions to perform by this hook

##### Header actions

###### Set

- **name**: Name of field to set
- **value**: Value to set to field, this will overwrite any value previously set

###### Add

- **name**: Name of field to add
- **value**: Value to set to field

###### Delete

- **name**: Name of field to delete

###### Replace

- **name**: Name of field to replace
- **value**: Value to search for
- **replacement**: Field value replacement

### strip

#### Using API

```rust,ignore
use vetis_rewrite::strip::{StripMode, StripRewriteHookConfig};

let config = StripRewriteHookConfig::builder()
    .matcher(
        PathMatcherConfig::builder()
            .add_path("/hello/world*")
            .build()
            .unwrap(),
    )
    .mode(StripMode::Prefix)
    .target("/api")
    .build()?;
```

#### vetis.yaml

```yaml
name: "strip_rewrite"
matcher:
  type: "path"
  paths:
    - "/hello/world*"
mode: "prefix"
target: "/api"
```

#### Configuration Options

- **matcher**: If set, this hook will be only called if request meet the criteria defined by him, otherwise, all requests will call this hook (optional)
- **mode**: Choose whether to strip the target from the **prefix** or **suffix** of the request path
- **target**: Path prefix or suffix to strip from the request URI

## License

Licensed under either of

- Apache License, Version 2.0
  (LICENSE-APACHE or <https://www.apache.org/licenses/LICENSE-2.0>)
- MIT license
  (LICENSE-MIT or <https://opensource.org/licenses/MIT>)

at your option.

## Author

Rogerio Pereira Araujo <rogerio.araujo@gmail.com>
