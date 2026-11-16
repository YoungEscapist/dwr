# dwl-rs

[dwl](https://codeberg.org/dwl/dwl) 0.9 (dwm для Wayland), переписанный на Rust.
Smithay не используется: под капотом, как и у оригинала, wlroots 0.20.

## Почему wlroots, а не «чистый Rust»

dwl — это ~4.7 тыс. строк клея поверх wlroots. Вся тяжёлая часть (DRM/KMS,
libinput, рендер, scene graph, xdg-shell, layer-shell, screencopy, Xwayland
и т.д.) живёт в wlroots. Варианты без Smithay:

| вариант | что это | итог |
|---|---|---|
| **wlroots через свой bindgen** | `build.rs` генерирует FFI к wlroots 0.20, libwayland-server, xkbcommon, libinput | **выбран**: 1:1 с dwl, все протоколы dwl 0.9 сразу |
| wlroots-rs | старые безопасные обёртки | заброшен (wlroots ≈0.6), не собирается |
| wayland-server (wayland-rs) + drm/gbm/input/xkbcommon/EGL | всё по отдельным крейтам | по сути писать свой Smithay; месяцы работы и без Xwayland |

## Устройство

- `build.rs`: bindgen по `wrapper.h` (те же заголовки, что у dwl) и
  wayland-scanner для двух wlr-протоколов.
- `src/listener.rs`: `wl_listener` в RAII-обёртке. Вместо `wl_container_of`
  у каждого слушателя есть указатель на владельца, а `Drop` отсоединяет его от
  сигнала. Поэтому `drop(Box<Client>)` снимает все слушатели клиента, и
  ручные `wl_list_remove` из dwl не нужны.
- `src/state.rs`: глобальное состояние (как статики в dwl.c). Доступ всегда
  через сырой указатель `g!().поле`, без долгоживущих `&mut`: wlroots
  повторно входит в наши обработчики.
- `src/dwl.rs`: dwl.c, имена функций те же. `src/client.rs`: client.h.
  `src/ime.rs`: ime.h. `src/xwayland.rs`: блок `#ifdef XWAYLAND`.
- `src/config.rs`: config.def.h. Бинды задаются через `enum Action` вместо
  пары «указатель на функцию + union Arg».
- Связные списки dwl (`clients`, `fstack`, `mons`, слои монитора) стали
  `Vec<*mut T>` с тем же порядком: новые элементы вставляются в начало.

Отличия от C-версии (исправления, а не новые функции):
- `exclusive_focus` стал enum; в dwl в одном месте `LayerSurface*` сравнивался
  с `wlr_layer_surface_v1*`, и такое сравнение никогда не срабатывало;
- у xdg_popup слушается ещё и destroy: попап, умерший до первого commit, не
  оставляет висящий слушатель;
- проверки на NULL там, где dwl падал бы при выключенных мониторах или без
  preferred mode.

## Сборка и запуск

```sh
nix-shell --run 'cargo build --release'           # с Xwayland (по умолчанию)
nix-shell --run 'cargo build --release --no-default-features'   # без Xwayland
./target/release/dwl-rs -s 'foot'                 # из tty
```

Ключи как у dwl: `-s команда` (stdin команды — статус для панели), `-d`
(отладочный лог wlroots), `-v`.

## Проверка

Сценарии лежат в `tests/`: headless-бэкенд, pixman, клиенты foot, xeyes
(Xwayland), swaybg, swaylock, wtype и wlrctl; кадры снимает grim. Тот же
сценарий прогоняется на C-dwl 0.9 из nixpkgs, и результаты сравниваются:
вывод статуса совпадает построчно, кадры отличаются на 0–183 пикселя из 921 600
(часы в приглашении и мигание курсора).

```sh
nix-shell -p grim wayland-utils wlr-randr foot wtype xorg.xeyes \
  --run 'sh tests/run-test.sh $PWD/target/debug/dwl-rs /tmp/dwl-rs-t1'
```

Лицензия: GPL-3.0, как у dwl (LICENSE*, сохранены лицензии dwm, sway и tinywl).
