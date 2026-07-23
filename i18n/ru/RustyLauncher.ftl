refresh = Обновить
create = Создать
cancel = Отменить
loading = Загрузка...
close = Закрыть
clear = Очистить
show-details = Подробнее
delete = Удалить
reset = Сбросить
back = Назад
check = Проверить
or = ИЛИ
go-to-bottom = Пролистать вниз
go-to-top = Пролистать вверх
width = Ширина
height = Длина
enabled = Включено
performance = Производительность
something-went-wrong = Что-то пошло не так...
no-search-results = Пока что здесь ничего нет.
per-page = на странице
sort-by = сортировка
yes = Да
no = Нет
error = Ошибка
please-wait = Подождите...

-mod = { $case ->
   *[nominative] мод
    [genetive] мода
    [plural] { $form ->
        [uppercase] Моды
       *[lowercase] моды
    }
    [genetive-plural] модов
    [instrumental-plural] модами
    [screaming] МОДЫ
}
-resourcepack = { $case ->
   *[nominative] ресурспак
    [genetive] ресурспака
    [plural] { $form ->
        [uppercase] Ресурспаки
       *[lowercase] ресурспаки
    }
    [genetive-plural] ресурспаков
    [instrumental-plural] ресурспаками
    [screaming] РЕСУРСПАКИ
}
-shaderpack = { $case ->
   *[nominative] шейдер
    [genetive] шейдера
    [plural] { $form ->
        [uppercase] Шейдеры
       *[lowercase] шейдеры
    }
    [genetive-plural] шейдеров
    [instrumental-plural] шейдерами
    [screaming] ШЕЙДЕРЫ
}

-profile = { $case ->
   *[nominative] профиль
    [genetive] профиля
    [plural] { $form ->
       *[uppercase] Профили
        [lowercase] профили
    }
    [genetive-plural] профилей
}

search = Поиск...
search-and-enter = Введите ваш поиск и нажмите Enter...
watermelon = Арбуз.

navbar-instances = { -profile(case: "plural", form: "uppercase") }
navbar-settings = Настройки
navbar-accounts = Аккаунты

inst-add = Создать профиль
inst-folder = Открыть папку { -profile(case: "genetive-plural") }
inst-zero = У Вас ещё нету ни одного { -profile(case: "genetive") }!
inst-loading = Загружаем { -profile(case: "plural", form: "lowercase") }...

inst-settings-title = Настройки { -profile(case: "genetive") } для { $name } - { $version }
inst-settings-back-title = Настройки { -profile(case: "genetive") }

inst-settings-open-mc-folder = Открыть папку Minecraft

inst-settings-mem-title = Настройки памяти
inst-settings-mem-min = Минимум
inst-settings-mem-max = Максимум

inst-settings-jvm-loading = Загружаем системные установки Джавы...
inst-settings-jvm-zero = Java не установлена на вашей системе, она будет автоматически установлена при скачивании { -profile(case: "genetive") }.
inst-settings-jvm-defaults = Загружать оптимизированные настройки
    .tooltip = Пробует использовать оптимизированные настройки Mojang ИЛИ выбрать оптимальные GC настройки для версии Java.
inst-settings-jvm-term = Логи в реальном времени
inst-settings-jvm-term-line = Лимит линий логов
inst-settings-jvm-title = Установки Джавы
inst-settings-jvm-arg-title = Аргументы Java

inst-settings-savefail = Не удалось сохранить настройки { -profile(case: "genetive") }, ошибка: { $error }
inst-cache-update-fail = Не удалось обновить { -profile } { $name }, ошибка: { $error }

inst-settings-jvm-dialog-btn = Открыть выбор Java
inst-settings-jvm-dialog-input-placeholder = Поиск по версии...
inst-settings-jvm-dialog-title = Выбор Java
inst-settings-jvm-dialog-major = Старшая
inst-settings-jvm-dialog-vendor = Вендор
inst-settings-jvm-dialog-version = Версия

inst-settings-launch-options-title = Параметры запуска
inst-settings-launch-options-window-size = Размер окна
inst-settings-launch-options-mangohud = Использовать MangoHud
    .tooltip = Пробует включить MangoHud поверх Minecraft. Для этого нужно чтобы MangoHud был глобально установлен на Вашей Linux системе.
inst-settings-launch-options-gamemode = Использовать Gamemode
    .tooltip = Пробует включить Gamemode. Для этого нужно чтобы Gamemode был глобально установлен на Вашей Linux системе.
inst-settings-launch-options-arg-title = Аргументы игры

inst-delete-title = Удалить { -profile }
inst-delete-msg = Это удалит все МИРЫ, { -mod(case: "screaming") }, { -resourcepack(case: "screaming") }, { -shaderpack(case: "screaming") } и ДРУГИЕ ДАННЫЕ. Вы уверены?
inst-delete-success = Успешно удалён { -profile }!
inst-delete-btn = Удалить (доступно через { $seconds })

inst-delete-fail = Не удалось удалить профиль, ошибка: { $error }

inst-creation-title = Создание { -profile(case: "genetive") }
inst-creation-manager = Менеджер { -profile(case: "genetive-plural") }
inst-creation-name = Имя { -profile(case: "genetive") }
inst-creation-modlnotsupported = { $version } (не поддерживается Вашим загрузчиком { -mod(case: "genetive-plural") }!)
inst-creation-name-input = Введите имя { -profile(case: "genetive") } здесь...
inst-creation-pick-modloader-version = Выберите версию загрузчика { -mod(case: "genetive-plural") } здесь...

inst-creation-err = { $kind ->
    [empty] Имя { -profile(case: "genetive") } не может быть пустым!
    [long] Имя { -profile(case: "genetive") } не может быть длинее 255 букв!
    [reserved] Имя { -profile(case: "genetive") } заблокировано Вашей операционной системой!
    [nover] Не выбрана версия!
    [taken] Это имя { -profile(case: "genetive") } уже занято!
   *[unknown] Ошибка...
}

inst-creation-toast-success = Успешно создали { -profile }!
inst-creation-toast-manifest = Не удалось загрузить версии, ошибка: { $error }
inst-creation-toast-creation = Не удалось создать { -profile }, ошибка: { $error }

version-type-release = Релиз
    .description = Стабильные релизы Minecraft. Рекоммендовано.
version-type-snapshot = Снапшот
    .description = Нестабильные релизы Minecraft, используемые для тестинга будущих релизов.
version-type-beta = Бета
    .description = Бета версии Minecraft (до 1.0).
version-type-alpha = Альфа
    .description = Самые ранние версии Minecraft.

modloader-desc-vanilla = Обычный Minecraft.
modloader-desc-fabric = Самый популярный вариант для новых версий. Очень хорошо работает на слабых ПК, используется многими оптимизационными { -mod(case: "instrumental-plural") }.
modloader-desc-quilt = Форк Fabric-а с дополнительными возможностями.
modloader-desc-neoforge = Современная алтернатива Forge. Стремится поддерживать { -mod(case: "plural") } Forge но это не гарантируется.
modloader-desc-forge = Самый старый загрузчик { -mod(case: "genetive-plural") } с самым большим каталогом { -mod(case: "genetive-plural") }.

inst-launch-toast-noacc = Не выбран аккаунт!
inst-launch-toast-noselectedacc = Выберите аккаунт!
inst-launch-toast-nojvm = Не найдена подходящая Java для этой версии :(
inst-launch-toast-nover = Не удалось загрузить информацию о версии, ошибка: { $error }.
inst-launch-toast-autoselecting = Выбираем Джаву { $major }...
inst-launch-toast-internalerr = Не удалось запустить Профиль. Внутренняя ошибка: { $error }.

modrinth-search-type-title = Ищем...
modrinth-category-title = Категории
modrinth-show-unsupported = Показывать несовместимые

modrinth-search-hit-title = { $title } от { $author }

# raw key value instead of variable, because for different languages variables may just not be enough
modrinth-version-pick-mod = Выберите версию { -mod(case: "genetive") } здесь...
modrinth-version-pick-resourcepack = Выберите версию { -resourcepack(case: "genetive") } здесь...
modrinth-version-pick-shader = Выберите версию { -shaderpack(case: "genetive") } здесь...

modrinth-version-add = Добавить в загрузки
modrinth-version-remove = Убрать из загрузок

modrinth-in-queue = [в очереди]
modrinth-installed = [установлено]
modrinth-items-in-queue = { $number } вещей в загрузках
# восклицательный знак!111!!!
modrinth-download = Скачать!
modrinth-dont-ask-again = Не спрашивать снова

# Здесь используем обычные key=value, ведь атрибуты - статичные, а в коде мы делаем match...

modrinth-show-unsupported-mod-tooltip = Показывает { -mod(case: "plural") } несовместимые с Вашей версией Minecraft. Из-за этого, мод может быть сломанным или вызывать вылеты.
modrinth-show-unsupported-resource-tooltip = Показывает { -resourcepack(case: "plural") } несовместимые с Вашей версией Minecraft. Из-за этого могут быть глюки с текстурами.
modrinth-show-unsupported-shader-tooltip = Показывает { -shaderpack(case: "plural") } несовместимые с Вашей версией Minecraft. Обычно, это мало на что влияет.

modrinth-index-downloads = Скачивания
modrinth-index-relevance = Популярность
modrinth-index-newest = Свежесть
modrinth-index-updated = Обновлённость
modrinth-index-follows = Подписчики

modrinth-icon-error-toast = Не удалось взять иконку в Modrinth. Ошибка: { $error }.

modrinth-cache-clear-dialog-text = Очищаем кэш иконок Modrinth. Это не должно длиться долго.

offline-acc-title = Создание оффлайн аккаунта
offline-acc-user = Ник
offline-acc-user-input = Введите свой ник здесь...

offline-acc-toast-success = Успешно создали оффлайн аккаунт!

offline-acc-err = { $kind ->
    [empty] Ник не может быть пустым!
    [short] Ник не может быть короче 3-х букв!
    [long] Ник не может быть длинее 16 букв!
    [invalid] Ник может содержать латинские буквы, цифры и нижние подчёркивания!
   *[unknown] Неожиданная ошибка
}

settings-general = Основные
settings-appearance = Внешний вид
settings-about = О приложении

settings-themes = Темы
settings-theme-import = + Импортировать тему

settings-mascot = Маскот
    .info = Это иконка, которая будет отображаться в нижнем левом углу.

settings-language = Язык

settings-link-dialog = Подтверждать открытие внешних ссылок
    .info = Действует только на странице Modrinth.

settings-logging = Шрифт логов
settings-logging-picker = Выберите свой любимый шрифт для логов...

settings-clear-modrinth-cache = Очистить кэш иконок Modrinth
    .info = Это очистит кэш иконок Modrinth. Может освободить чуть-чуть места на диске.

settings-danger = Опасная зона
settings-reset = Сбросить настройки до заводских
    .info = Это сбросит все настройки лаунчера до заводских (кроме языка).
settings-reset-accounts = Удалить данные об аккаунтах
    .info = Это удалит все данные об аккаунтах из лаунчера.

acc-add-offline = Добавить оффлайн аккаунт
offline = Offline
acc-add = Добавить { $provider } аккаунт

acc-manager = Менеджер аккаунтов
acc-oauth-sub = Нажмите этот текст, и введите код: { $code }
acc-oauth-title = Войти

dialogs-setting-reset-confirm = Это сбросит все настройки до заводских. Вы уверены?
dialogs-account-reset-confirm = Это удалит все данные об аккаунтах. Вы уверены?
dialogs-modrinth-cache-clear-confirm = Это очистит кэш иконок Modrinth. Вы уверены?
dialogs-inst-kill-confirm = Это ОСТАНОВИТ Профиль, и возможно ПОВРЕДИТ сохранению миров. Используйте это только, когда Профиль ЗАВИС!

dialogs-setting-reset = Успешно сбросили настройки до заводских.
dialogs-account-reset = Успешно удалили все данные об аккаунтах.
dialogs-modrinth-cache-clear = Успешно очистили кэш иконок Modrinth.

auth-toast-success = Успешно зашли в аккаунт { $user }!
auth-toast-already-exists = Аккаунт { $user } уже добавлен!
auth-toast-cancel = Вход отменён.

dialog-error-settings-title = Не удалось загрузить настройки
dialog-error-themes-title = Не удалось загрузить тему
dialog-error-account-store-title = Не удалось загрузить данные об аккаунтах
dialog-error-modrinth-icon-cache-title = Не удалось загрузить данные о кэше Modrinth
dialog-error-inst-settings-title = Не удалось сохранить настройки { -profile(case: "genetive") }
dialog-error-inst-creation-title = Не удалось создать { -profile }
dialog-error-account-title = Не удалось войти в аккаунт
dialog-error-modrinth-icon-cache-clear-title = Не удалось очистить кэш иконок Modrinth

try-save-settings = Не удалось сохранить настройки, ошибка: { $error }.
try-save-account-data = Не удалось сохранить данные об аккаунтах, ошибка: { $error }.

downloading-minecraft = Скачиваем Minecraft...
downloading-skin-system = Скачиваем систему скинов...
downloading-mod-modrinth = Скачиваем { -mod(case: "plural") } с Modrinth...
downloading-resourcepack-modrinth = Скачиваем { -resourcepack(case: "plural") } с Modrinth...
downloading-shaderpack-modrinth = Скачиваем { -shaderpack(case: "plural") } с Modrinth...

download-toast-success = Скачивание завершено!

download-errors = { $number ->
    [one] Не удалось скачать { $number } файл.
    [few] Не удалось скачать { $number } файла.
   *[many] Не удалось скачать { $number } файлов.
}
download-errors-title = Некоторые файлы не удалось скачать :(

download-cancel = Скачивание отменено.

download-prep-title = Подготавливаемся к скачиванию...
download-prep-sub = { $kind ->
   *[manifest] Запускаем скачивание Minecraft...
    [skin] Запускаем скачивание системы скинов...
    [forge] Запускаем скачивание { $name }...
}
download-prep-fail = Не удалось начать скачивание. Ошибка: { $error }.

forge-title = Устанавливаем { $name }...
forge-cancel = Отменена установка { $name }.
forge-errors = Фатальная ошибка при установке { $name } :(
forge-complete = Установка { $name } завершена :)

log-window-title = Логи для { $instance }
log-window-title-stopped = Логи для { $instance } (Завершено)

mc-mod = { $number ->
    [one] { -mod }
   *[other] { -mod(case: "plural", form: "uppercase") } 
}

settings-clear-modrinth-cache = Очистить кэш иконок Modrinth
    .info = Это очистит кэш иконок Modrinth. Может освободить чуть-чуть места на диске.
mc-resourcepack = { $number ->
    [one] { -resourcepack }
   *[other] { -resourcepack(case: "plural", form: "uppercase") } 
}
mc-shader = { $number ->
    [one] { -shaderpack }
   *[other] { -shaderpack(case: "plural", form: "uppercase") } 
}

open-link = Открыли ссылку, проверьте Ваш браузер!
clipboard-copied = Скопировано в буфер обмена!

link-open-warn = Сейчас вы перейдёте на ссылку { $link }. Вы уверены?
link-open-title = Открыть ссылку

generic-error = { $kind ->
    [network] Не удалось подключится к { $what }, пожалуйста проверьте Ваше подключение к интернету. Ошибка: { $error }.
    [serialization] Произошла ошибка при получении данных от { $what }. Ошибка: { $error }.
   *[unknown] Неизвестная ошибка от { $what }: { $error }
}

download-error-io = I/O ошибка во время скачивания, путь к файлу: { $path }. Ошибка: { $error }.
download-error-network = Ошибка сети: { $error }.
download-error-checksum = Скачанный файл не соответствует хэшу: ожиданно { $expected }, получено { $got }.

reqwest-error-generic = Произошла неизвестная ошибка сети: { $error }.
reqwest-error-status = Ошибка сети: от сервера получен ошибочный статус ({ $status }). Попробуйте снова позже.
reqwest-error-timeout = Ошибка сети: превышено время ожидания для запроса. Проверьте Ваше подключение к интернету.
reqwest-error-connection = Ошибка сети: ошибка подключения. Проверьте Ваше подключение к интернету. Ошибка: { $error }.
reqwest-error-body = Ошибка сети: ошибка при чтении тела запроса. Проверьте Ваше подключение к интернету. Ошибка: { $error }.
reqwest-error-decode = Ошибка сети: ошибка при декодировании запроса. Ошибка: { $error }.

io-error-generic = Произошла неизвестная ошибка I/O: { $error }.
io-error-not-found = Ошибка: файл не найден.
io-error-already-exists = Ошибка: файл уже существует.
io-error-not-dir = Ошибка: файл не папка.
io-error-storage-full = Ошибка: на Вашем устройстве не достаточно места. Освободите место на диске.
io-error-invalid-filename = Ошибка: некорректное имя файла. Попробуйте использовать другое имя.
io-error-unexpected-eof = Ошибка: при I/O был получен неожиданный EOF.
io-error-oom = Ошибка: не достаточно оперативной памяти.

json-error = Ошибка при парсинге JSON: { $error }.
toml-de-error = Ошибка при парсинге TOML: { $error }.
toml-ser-error = Ошибка при сериализации TOML: { $error }.

zip-error-generic = Произошла неизвестная ошибка с zip: { $error }.
zip-error-invalid-archive = Ошибка при работе с zip: недействительный архив. Доп. информация: { $info }.
zip-error-unsupported-archive = Ошибка при работе с zip: неподержанный архив. Доп. информация: { $info }.

join-paths-error = Ошибка при соединении путей к файлам. Это очень редкая ошибка которая не должна происходить. Попробуйте переустановить { -profile }. Ошибка: { $error }.

no-file-picked-error = Не выбран файл!

dynamic-title-instance-settings = Настройки { -profile(case: "genetive") }

dynamic-title-modrinth-mods = Браузер { -mod(case: "genetive-plural") } Modrinth
dynamic-title-modrinth-resourcepacks = Браузер { -resourcepack(case: "genetive-plural") } Modrinth
dynamic-title-modrinth-shaderpacks = Браузер { -shaderpack(case: "genetive-plural") } Modrinth
dynamic-title-modrinth = Браузер Modrinth
