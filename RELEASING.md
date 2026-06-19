# Публикация релиза

1. Убедиться, что рабочее дерево чистое и версия одинакова в обоих
   `Cargo.toml`.
2. Проверить доступность имён `mik32-runtime-macros` и `mik32-runtime` на
   crates.io.
3. Выполнить проверки:

   ```console
   cargo fmt --all -- --check
   cargo package -p mik32-runtime-macros
   ```

4. Сначала опубликовать proc-macro:

   ```console
   cargo publish -p mik32-runtime-macros
   ```

5. Дождаться появления версии в crates.io index, затем проверить и
   опубликовать runtime:

   ```console
   cargo package -p mik32-runtime
   cargo publish -p mik32-runtime
   ```

6. Создать git tag `v0.1.0` и GitHub Release по записи из `CHANGELOG.md`.

Команды `cargo publish` изменяют внешнее состояние и должны выполняться только
после явного подтверждения владельца проекта.
