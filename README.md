<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="logo/banner-dark-theme.svg">
    <img src="logo/banner-light-theme.svg" alt="dbdcx" width="180">
  </picture>
</p>
<p align="center"><strong>USACE: U.S. Dams, Levees and Ports</strong></p>

---

A [dbdcx](https://github.com/dbdcx/dbdc-extension-sdk) extension. The dams, levee systems, locks and principal ports of
the United States, from the Army Corps of Engineers. [More](docs/usace.md).

```sql
SELECT * FROM usace_dams(ARRAY[-95.6, 29.6, -95.2, 29.9]) LIMIT 10
```

```sh
bazel build //:usace   # bazel-bin/usace.wasm
bazel test //...
```

`dbdcx.yaml` declares the extension. A tag `v<version>` publishes a signed release, with the workflow of the SDK.
