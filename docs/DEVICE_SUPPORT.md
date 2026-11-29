# Поддержка устройств

Общий API и plugin runtime находятся в `betteryam-runtime/`. Каждый daemon
подключает адаптер аппаратного обеспечения. В таблице перечислены профили,
которые сейчас есть в репозитории; на других моделях и прошивках возможности
могут отличаться.

## Профили устройств

| Профиль | Кольцо LED | Порядок каналов | Датчик приближения | Часы |
| --- | --- | --- | --- | --- |
| `yandexmini` | 6 RGB-элементов | BGR | Поддерживается профилем | Нет |
| `yandexmicro` (Station Lite) | 3 RGB-элемента | RGB | Не поддерживается | Нет |
| `yandexmini3` (Station Mini 3) | 6 RGB-элементов | BGR | Не поддерживается | 4 цифры, 32 сегмента |
| `yandexmini2` (Station Mini 2) | 6 RGB-элементов | RGB | Не поддерживается | Нет |

Mini использует собственный I2C backend; Lite и Mini 2 записывают значения в
узлы sysfs через общий backend `betteryam_runtime::sysfs_led::SysfsLeds`; Mini 3 пишет кадр в framebuffer логотипа. Это детали
адаптеров, а не часть Lua API. Плагины должны использовать `device.led_count`
и capabilities `led.ring.rgb` и `led.ring.<count>`, не предполагая число
элементов или порядок каналов.

Часы adapter подключает необязательным `ClockBackend`; без него capabilities
`clock.*` равны `false`. Флаг `sensors_ambient_light` в профиле adapter-а
включает поиск IIO-датчиков освещённости (`kind: "ambient_light"`).

## Capability-driven доступность

Для операций, зависящих от аппаратуры или системных интерфейсов, проверяйте
capabilities из `GET /api/device` или соответствующий метод
`alice.<api>.is_available()`. Доступность может зависеть от обнаруженного
оборудования, системных утилит, прав и текущего состояния runtime. Само
наличие маршрута или Lua-метода не гарантирует поддержку операции.

Получайте датчики и их идентификаторы через `alice.sensors.list()`, а не
зашивайте идентификаторы отдельной модели. Статус Bluetooth и управление
питанием — отдельные возможности; объявляйте scan, pair и connect только при
наличии подходящего backend. Аналогично проверяйте capabilities для громкости,
аудио, дисплея, часов, input, IPC и Wi-Fi.

## Yandex Mini 3

Daemon `yandexmini3` выбирается по hostname `Yandex-Mini3-XXXX` (manifest ID
`yandex-mini3`). Ядро колонки AArch64, userland — 32-bit ARMhf с glibc, поэтому
daemon собирается статическим `aarch64-unknown-linux-musl`, а профиль сообщает
`architecture: "aarch64"`: статические AArch64 musl binary-пакеты запускаются,
динамически слинкованные AArch64-программы не найдут системных библиотек.

- **LED ring:** `led.ring.rgb`, `led.ring.6`, `led.pattern.v1`. Кольцо — framebuffer
  `/dev/fb0` 6×1 точек по 24 бита в порядке BGR; daemon проверяет геометрию по
  `/sys/class/graphics/fb0` и без неё не запускается. Значения пишутся как есть,
  без гамма- и цветокоррекции. Во время разговора с Алисой прошивка рисует свои
  анимации поверх кадра плагина.
- **Часы:** `clock`, `clock.time`, `clock.segments`, `clock.off` и feature
  `display.clock.segment.v1`, если доступны все 32 сегмента
  `/sys/class/leds/bergamot:white:clock*`. `GET /api/clock` возвращает их имена:
  `A0`…`G3` (сегменты A–G четырёх позиций слева направо), `DEGREE`, `DH`, `DL`
  (двоеточие) и `DM`. `segments` задаёт кадр целиком: неперечисленные сегменты
  гасятся. `time` принимает `HH:MM`, `H:MM` или до четырёх символов из цифр,
  `-` и пробелов. `off` возвращает часы прошивке: daemon сразу рисует текущее
  время в формате 24 ч на штатной яркости (`clock_display_settings.dat`,
  часовой пояс — из `geosync.state`), чтобы следующая смена минуты у прошивки
  не оставила погасших сегментов; если штатные часы выключены, дисплей гасится.
  Прошивка продолжает рисовать время на смене минуты и анимации Алисы поверх
  кадра плагина, поэтому плагин, которому нужен постоянный кадр, должен
  периодически его обновлять.
- **Громкость:** ALSA control `Master` на card 0 (0..255).
- **Аудио:** `aplay` в устройство по умолчанию — общий dmix прошивки, Алиса
  продолжает работать.
- **Сенсоры:** ambient light sensor LTR-308 через IIO
  (`in_intensity_input`), `kind: "ambient_light"`, `unit: "lux"`, capability
  `sensors.ambient_light`. Proximity sensor нет. `sensors.ambient_light.configure`
  недоступна: усиление и время интеграции датчика перенастраивает прошивка.
- **Input:** `gpio-keys` и сенсорные кнопки `aw933xx` через Linux input.
- **Bluetooth:** `bluetooth.status` по `rfkill`; сервер — BlueZ `bluetoothd`.
  Управление питанием недоступно: скрипта питания BSA в прошивке нет.
- **Wi-Fi:** `wpa_cli`; `hostapd` в прошивке нет, поэтому `wifi.ap` равна
  `false`.
- **Недоступно:** `display`, `sensors.proximity`, `sensors.control`,
  `ipc.alarm`, `ipc.speech`, `bluetooth.power`.

## Yandex Mini 2

Daemon `yandexmini2` выбирается по hostname `yandex-mini2-XXXX` (manifest ID
`yandex-mini2`). Проверено на YNDX-00021 (версия без часов): Amlogic A113 (AXG),
Cortex-A53, ядро Linux 4.9 AArch64, Buildroot userland, `/` — read-only UBIFS.
Daemon собирается статическим `aarch64-unknown-linux-musl`.

- **LED ring:** `led.ring.rgb`, `led.ring.6`, `led.pattern.v1`. 18 узлов
  `/sys/class/leds/mini2:{red,green,blue}:ring1..6/brightness` (0..255), кадр
  пишется в порядке RGB. Без любого из узлов daemon не запускается. Прошивка
  рисует свои анимации поверх кадра плагина.
- **Часы:** adapter не подключает `ClockBackend`, `clock.*` равны `false`.
  Узлов `mini2:white:clock*` на YNDX-00021 нет; версия с часами (YNDX-00020)
  не проверялась.
- **Сенсоры:** датчиков приближения и освещённости нет (`iio:device0` — АЦП
  `meson-axg-saradc`), `sensors.*` равны `false`.
- **Громкость:** ALSA control `Master` через `/usr/bin/amixer`.
- **Аудио:** `/usr/bin/aplay`.
- **Input:** `sar0_pad0` и `AML-AUGESOUND Headphones` через Linux input.
- **Bluetooth:** `bluetooth.status`. Управление питанием недоступно: скрипта
  `bsa_server_run.sh` в прошивке нет.
- **Wi-Fi:** `wpa_cli` (`/usr/sbin`); `hostapd` нет, поэтому `wifi.ap` равна
  `false`.
- **Недоступно:** `clock.*`, `display`, `sensors.*`, `ipc.alarm`,
  `ipc.speech`, `bluetooth.power`, `wifi.ap`.

## Добавление устройства

Для новой модели добавьте daemon и адаптер, который передаёт общему runtime
профиль и аппаратные backend-ы. Не добавляйте в общий API проверки модели,
аппаратных адресов, путей sysfs или фиксированного числа LED. Порядок работы
описан в [руководстве по добавлению устройства](./ADDING_DEVICES.md).
