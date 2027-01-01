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
something-went-wrong = Что-то пошло не так...
no-search-results = Пока что здесь ничего нет.
sort-by = сортировать по
per-page = на странице
yes = Да
no = Нет
error = Ошибка
please-wait = Подождите...
nothing = Ничего
unknown = Неизвестно
always = Всегда
never = Никогда
scroll-to-start = Прокрутить в начало
scroll-to-bottom = Прокрутить в конец
change = Сменить
add = Добавить
preview = Предпросмотр
kill = Завершить
path = Путь
name = Имя
checking = Проверка...
update = Обновить
left = Слева
right = Справа
select-all = Выбрать всё
deselect-all = Снять выделение
website = Веб-сайт
version = Версия

-mod = { $case ->
   *[nominative] мод
    [genitive] мода
    [plural] { $form ->
        [uppercase] Моды
       *[lowercase] моды
    }
    [genitive-plural] модов
    [instrumental-plural] модами
    [screaming] МОДЫ
}
-resourcepack = { $case ->
   *[nominative] ресурспак
    [genitive] ресурспака
    [plural] { $form ->
        [uppercase] Ресурспаки
       *[lowercase] ресурспаки
    }
    [genitive-plural] ресурспаков
    [instrumental-plural] ресурспаками
    [screaming] РЕСУРСПАКИ
}
-shaderpack = { $case ->
   *[nominative] шейдер
    [genitive] шейдера
    [plural] { $form ->
        [uppercase] Шейдеры
       *[lowercase] шейдеры
    }
    [genitive-plural] шейдеров
    [instrumental-plural] шейдерами
    [screaming] ШЕЙДЕРЫ
}

-profile = { $case ->
   *[nominative] { $form ->
        [uppercase] Профиль
       *[lowercase] профиль
    }
    [genitive] профиля
    [plural] { $form ->
       *[uppercase] Профили
        [lowercase] профили
    }
    [genitive-plural] профилей
}

-skin-system = Ely.by
-content-store = Modrinth

search = Поиск...
watermelon = Арбуз.

navbar-profiles = { -profile(case: "plural", form: "uppercase") }
navbar-settings = Настройки
navbar-accounts = Аккаунты

inst-add = Создать { -profile }
inst-folder = Открыть папку { -profile(case: "genitive") }
inst-loading = Загрузка { -profile(case: "plural", form: "lowercase") }...
inst-add-profiles = Добавить { -profile(case: "plural", form: "lowercase") }

inst-settings-title = Настройки { -profile(case: "genitive") } { $name } — { $version }
inst-settings-back-title = Настройки { -profile(case: "genitive") }

inst-settings-minecraft-version = Версия Minecraft: { $version }
inst-settings-change-profile-name = Сменить имя { -profile(case: "genitive") }
inst-settings-use-ely-patch = Скачивать и применять патч { -skin-system }
    .info = Патч нужен для того, чтобы менять скины Mojang на скины { -skin-system }.
inst-settings-use-ely-patch-with-ely-account = С аккаунтом { -skin-system }

inst-settings-open-mc-folder = Открыть папку Minecraft

inst-settings-mem-title = Настройки памяти
inst-settings-mem-min = Минимум
inst-settings-mem-max = Максимум

inst-settings-jvm-defaults = Загружать оптимизированные настройки
    .tooltip = При включении подбираются оптимальные настройки Java для производительности.
inst-settings-jvm-title = Выбор Java
inst-settings-jvm-args-title = Пользовательские аргументы Java
inst-settings-jvm-args-presets = Пресеты аргументов Java...

inst-settings-savefail = Не удалось сохранить настройки { -profile(case: "genitive") }, ошибка: { $error }
inst-cache-update-fail = Не удалось обновить { -profile } { $name }, ошибка: { $error }

inst-settings-jvm-dialog-btn = Выбор Java...
inst-settings-jvm-dialog-input-placeholder = Поиск по версии...
inst-settings-jvm-dialog-title = Выбор Java
inst-settings-jvm-dialog-no-java-downloads-available = Не найдена Java от Mojang для вашей платформы!

inst-settings-add-mods = Добавить { -mod(case: "plural") }...
inst-settings-add-resourcepacks = Добавить { -resourcepack(case: "plural") }...
inst-settings-add-shaderpacks = Добавить { -shaderpack(case: "plural") }...
inst-settings-check-for-updates = Проверить наличие обновлений

inst-settings-mods-unavailable = { -mod(case: "plural", form: "uppercase") } не доступны в Vanilla.

inst-settings-sandbox = Песочница
inst-settings-sandbox-enable = Включить песочницу
    .info = Песочница помогает защитить ваш компьютер от вредоносных модов, ограничивая доступ игры.
inst-settings-sandbox-allow-network = Разрешить доступ к сети
inst-settings-sandbox-read-only-paths = Пути только для чтения
    .info = Дополнительные пути которые игра может читать в песочнице.
inst-settings-sandbox-read-write-paths = Пути для чтения и записи
    .info = Дополнительные пути которые игра может читать и записывать в песочнице.

inst-settings-launch-options-title = Параметры запуска
inst-settings-launch-options-wrapper-args-title = Пользовательские аргументы обёртки
inst-settings-launch-options-wrapper-args-presets = Пресеты аргументов обёртки...
inst-settings-launch-options-game-args-title = Пользовательские аргументы игры
inst-settings-launch-options-game-args-presets = Пресеты аргументов игры...
inst-settings-launch-options-real-time-logging = Логи в реальном времени

inst-move-to-trash-title = Переместить { -profile } в корзину
inst-move-to-trash-warning = Это переместит { -profile } в корзину вместе с мирами, их достижениями, сохранёнными серверами и другими данными. Вы уверены?

inst-moved-to-trash = { -profile(form: "uppercase") } перемещён в корзину!

inst-creation-title = Создание { -profile(case: "genitive") }
inst-creation-manager = Менеджер { -profile(case: "genitive-plural") }
inst-creation-name = Имя { -profile(case: "genitive") }
inst-creation-name-input = Имя { -profile(case: "genitive") } ({ $version })
inst-creation-name-input-fallback = Имя { -profile(case: "genitive") }
inst-creation-pick-modloader-version = Выберите версию загрузчика { -mod(case: "genitive-plural") }...
inst-creation-modloader-unsupported = Нет доступных версий { $modloader } для { $version }.
inst-creation-version-not-selected = Выберите версию игры, чтобы создать { -profile }!
inst-creation-modloader-version-not-selected = Выберите версию загрузчика модов или переключитесь на Vanilla, чтобы создать { -profile }!
inst-creation-modloader-version = Версия загрузчика модов

inst-creation-toast-success = { -profile(form: "uppercase") } создан!
inst-creation-toast-manifest = Не удалось загрузить версии, ошибка: { $error }
inst-creation-toast-creation = Не удалось создать { -profile }, ошибка: { $error }

version-type-release = Релиз
    .description = Стабильные релизы Minecraft. Рекомендуется.
version-type-snapshot = Снапшот
    .description = Нестабильные релизы Minecraft, используемые для тестирования будущих релизов.
version-type-beta = Бета
    .description = Бета-версии Minecraft (до 1.0).
version-type-alpha = Альфа
    .description = Самые ранние версии Minecraft.

modloader-desc-vanilla = Обычный Minecraft.
modloader-desc-fabric = Самый популярный вариант для новых версий. Легковесный, используется многими оптимизационными { -mod(case: "instrumental-plural") }.
modloader-desc-quilt = Форк Fabric с дополнительными возможностями.
modloader-desc-neoforge = Современная альтернатива Forge. Стремится к обратной совместимости с Forge, но она не гарантируется.
modloader-desc-forge = Самый старый загрузчик { -mod(case: "genitive-plural") } с самым широким охватом версий и самым большим каталогом { -mod(case: "genitive-plural") }.
modloader-desc-ornithe = Порт Fabric на версии ниже 1.14.4.

inst-launch-toast-noacc = Не выбран аккаунт!
inst-launch-toast-noselectedacc = Выберите аккаунт!
inst-launch-toast-nojvm = Не найдена подходящая Java для этой версии :(
inst-launch-toast-nover = Не удалось загрузить информацию о версии, ошибка: { $error }.
inst-launch-toast-autoselecting = Автовыбор Java { $major }...
inst-launch-toast-internalerr = Не удалось запустить { -profile }. Внутренняя ошибка: { $error }.

modrinth-category-title = Категории
modrinth-unsupported-mod = Неподдерживаемые { -mod(case: "plural") }
modrinth-unsupported-resourcepack = Неподдерживаемые { -resourcepack(case: "plural") }
modrinth-unsupported-shader = Неподдерживаемые { -shaderpack(case: "plural") }
modrinth-unsupported-other = Неподдерживаемые { $other }
modrinth-no-ai = Без ИИ
modrinth-select-category-placeholder = Категория для добавления

modrinth-pick-version = Выбрать версию

modrinth-version-add = Выбрать для скачивания
modrinth-version-remove = Отменить выбор для скачивания

modrinth-in-queue = [выбрано для скачивания]
modrinth-installed = [установлено]
modrinth-items-in-queue = Выбрано для скачивания: { $number }

modrinth-dont-ask-again = Не спрашивать снова

modrinth-select-mod = Выберите { -mod }
modrinth-select-resourcepack = Выберите { -resourcepack }
modrinth-select-shader = Выберите { -shaderpack }
modrinth-select-other = Выберите { $other }

modrinth-no-description-provided = Описание отсутствует

# Здесь используем обычные key=value: атрибуты статичны, а в коде мы делаем match...

modrinth-show-unsupported-mod-tooltip = Показывает { -mod(case: "plural") }, несовместимые с вашей версией Minecraft. Из-за этого мод может работать некорректно или вызывать вылеты.
modrinth-show-unsupported-resource-tooltip = Показывает { -resourcepack(case: "plural") }, несовместимые с вашей версией Minecraft. Из-за этого возможны проблемы с текстурами.
modrinth-show-unsupported-shader-tooltip = Показывает { -shaderpack(case: "plural") }, несовместимые с вашей версией Minecraft. Обычно это почти ни на что не влияет.

modrinth-index-downloads = Скачивания
modrinth-index-relevance = Релевантность
modrinth-index-newest = Сначала новые
modrinth-index-updated = Недавно обновлённые
modrinth-index-follows = Подписчики

modrinth-icon-error-toast = Не удалось получить иконку с { -content-store }. Ошибка: { $error }.

http-cache-clearing = Очистка дискового кэша...
http-cache-cleared = Дисковый кэш очищен!

offline-acc-title = Создание офлайн-аккаунта
offline-acc-user-input = Имя пользователя
offline-acc-allow-non-latin-characters = Разрешить нелатинские символы

offline-acc-toast-success = Офлайн-аккаунт создан!

offline-acc-empty = Введите имя пользователя!
offline-acc-short = Имя пользователя не может быть короче { $min } символов!
offline-acc-non-latin-characters = Имя пользователя не может содержать нелатинские символы!

change-profile-name-title = Сменить имя { -profile(case: "genitive") }
change-profile-name-input = Новое имя
change-profile-name-toast = Имя { -profile(case: "genitive") } изменено!

settings-general = Основные
settings-appearance = Внешний вид
settings-about = О приложении

settings-themes = Темы
settings-custom-themes = Пользовательские темы

settings-sidebar-placement = Размещение боковой панели

settings-scale-factor = Масштаб
    .info = Это управляет масштабом всех окон приложения.

settings-mascot = Маскот
    .info = Это иконка, которая будет отображаться внизу боковой панели.
    .placeholder = Выберите любимую иконку...

settings-language = Язык

settings-hardware-acceleration = Аппаратное ускорение
    .info = Использует видеокарту для более плавной работы лаунчера. Требуется перезапуск!

settings-automatic-java-download = Автоматически скачивать Java

settings-automatic-java-download-missing = Требуемая Java отсутствует

settings-link-dialog = Подтверждать открытие внешних ссылок
    .info = Действует только для браузера { -content-store }.

settings-unstable-update-releases = Разрешать обновления на нестабильные версии
    .info = Включает Альфа и Бета версии в проверке на обновления.

settings-monospace-font = Моноширинный шрифт
    .info = Этот шрифт будет использоваться для отображения логов и ошибок лаунчера.
settings-monospace-font-picker = Выберите моноширинный шрифт...

settings-clear-cache = Очистить дисковый кэш
    .info = Это очистит дисковый кэш лаунчера. Может освободить немного места на диске.

settings-danger = Опасная зона
settings-reset = Сбросить настройки до значений по умолчанию
    .info = Это сбросит все настройки лаунчера до значений по умолчанию (кроме языка).

settings-about-version = Версия { $version }
settings-about-made-by = Сделано { $authors }
settings-about-open-logs-folder = Открыть папку логов

acc-add-offline = Добавить офлайн-аккаунт
offline = Офлайн
acc-add = Добавить аккаунт { $provider }

acc-add-accounts = Добавить аккаунты

acc-make-primary = Сделать основным
acc-change-skin = Сменить скин
acc-view-skin = Посмотреть скин

auth-toast-success = Вход выполнен: { $user }!
auth-toast-already-exists = Аккаунт { $user } уже добавлен!
auth-toast-cancel = Вход отменён.

dialog-error-settings-title = Не удалось загрузить настройки
dialog-error-themes-title = Не удалось загрузить тему
dialog-error-account-store-title = Не удалось загрузить/сохранить данные аккаунтов
dialog-error-cache-title = Не удалось загрузить дисковый кэш
dialog-error-inst-settings-title = Не удалось сохранить настройки { -profile(case: "genitive") }
dialog-error-inst-metadata-title = Не удалось сохранить метаданные { -profile(case: "genitive") }
dialog-error-rinth-download-task-title = Не удалось сохранить метаданные { -content-store } для { -profile(case: "genitive") }
dialog-error-inst-creation-title = Не удалось создать { -profile }
dialog-error-account-title = Не удалось войти в аккаунт
dialog-error-download-entries-title = Не удалось подготовить скачивание
dialog-error-launching-profile-title = Не удалось запустить { -profile }
dialog-error-move-to-trash-title = Не удалось переместить { -profile } в корзину

try-save-settings = Не удалось сохранить настройки, ошибка: { $error }.
try-save-account-data = Не удалось сохранить данные аккаунтов, ошибка: { $error }.

downloading-minecraft = Скачивание Minecraft...
downloading-ely-patch = Скачивание патчей { -skin-system }...
downloading-authlib-injector = Скачивание authlib-injector...
downloading-java = Скачивание Java...
downloading-mod-modrinth = Скачивание { -mod(case: "genitive-plural") }...
downloading-resourcepack-modrinth = Скачивание { -resourcepack(case: "genitive-plural") }...
downloading-shaderpack-modrinth = Скачивание { -shaderpack(case: "genitive-plural") }...

download-files-left = { $files_downloaded } / { $files_total } файлов скачано

download-toast-success = Скачивание завершено!

download-errors = { $number ->
    [one] Не удалось скачать { $number } файл.
    [few] Не удалось скачать { $number } файла.
   *[many] Не удалось скачать { $number } файлов.
}
download-errors-title = Некоторые файлы не удалось скачать :(

download-cancel = Скачивание отменено.

preparing-for-download-minecraft = Подготовка к скачиванию Minecraft...
preparing-for-download-java = Подготовка к скачиванию Java...
preparing-for-download-ely-patch = Подготовка к скачиванию патчей { -skin-system }...
preparing-for-download-authlib-injector = Подготовка к скачиванию authlib-injector...
preparing-for-download-modrinth = Подготовка к скачиванию с { -content-store }...

log-window-title = Логи для { $instance }
log-window-title-stopped = Логи для { $instance } (завершено)

mc-mod = { $number ->
    [one] { -mod }
   *[other] { -mod(case: "plural", form: "uppercase") }
}
mc-resourcepack = { $number ->
    [one] { -resourcepack }
   *[other] { -resourcepack(case: "plural", form: "uppercase") }
}
mc-shader = { $number ->
    [one] { -shaderpack }
   *[other] { -shaderpack(case: "plural", form: "uppercase") }
}

open-link = Ссылка открыта, проверьте браузер!
clipboard-copied = Скопировано в буфер обмена!

link-open-warn = Вы собираетесь открыть ссылку { $link }. Вы уверены?
link-open-title = Открыть ссылку

reqwest-error-generic = Произошла неизвестная ошибка сети: { $error }.
reqwest-error-status = Ошибка сети: сервер вернул ошибочный статус ({ $status }). Попробуйте позже.
reqwest-error-timeout = Ошибка сети: превышено время ожидания запроса. Проверьте ваше подключение к интернету.
reqwest-error-connection = Ошибка сети: ошибка подключения. Проверьте ваше подключение к интернету. Ошибка: { $error }.
reqwest-error-body = Ошибка сети: ошибка при чтении тела ответа. Проверьте ваше подключение к интернету. Ошибка: { $error }.
reqwest-error-decode = Ошибка сети: ошибка при декодировании ответа. Ошибка: { $error }.

io-error-generic = Произошла неизвестная ошибка ввода-вывода: { $error }.
io-error-not-found = Ошибка: файл не найден.
io-error-already-exists = Ошибка: файл уже существует.
io-error-not-dir = Ошибка: указанный путь не является каталогом.
io-error-storage-full = Ошибка: на вашем устройстве недостаточно места. Освободите место на диске.
io-error-invalid-filename = Ошибка: некорректное имя файла. Попробуйте использовать другое имя.
io-error-unexpected-eof = Ошибка: при операции ввода-вывода получен неожиданный EOF.
io-error-oom = Ошибка: недостаточно оперативной памяти.

json-error = Ошибка при разборе JSON: { $error }.
toml-de-error = Ошибка при разборе TOML: { $error }.
toml-ser-error = Ошибка при сериализации TOML: { $error }.

zip-error-generic = Произошла неизвестная ошибка zip: { $error }.
zip-error-invalid-archive = Ошибка при работе с zip: недействительный архив. Доп. информация: { $info }.
zip-error-unsupported-archive = Ошибка при работе с zip: неподдерживаемый архив. Доп. информация: { $info }.

join-paths-error = Ошибка при объединении путей. Это очень редкая ошибка, которая не должна происходить. Попробуйте переустановить { -profile }. Ошибка: { $error }.
image-operation-error = Ошибка операции с изображением: { $error }.
http-date-error = Ошибка разбора даты HTTP: { $error }.
system-time-error = Ошибка системного времени: { $error }.
move-to-trash-error = Ошибка при перемещении в корзину: { $error }.
tokio-join-error = Ошибка ожидания задачи Tokio: { $error }.

no-file-picked-error = Не выбран файл!

title-instance-settings = Настройки { -profile(case: "genitive") }

title-modrinth-mods = { -mod(case: "plural", form: "uppercase") } { -content-store }
title-modrinth-resourcepacks = { -resourcepack(case: "plural", form: "uppercase") } { -content-store }
title-modrinth-shaderpacks = { -shaderpack(case: "plural", form: "uppercase") } { -content-store }
title-modrinth = { -content-store }

title-logs = Логи { $name }
title-logs-exited = Логи { $name } (завершено)

minecraft-logs-uploaded = Логи Minecraft загружены
minecraft-logs-uploaded-link = Нажмите здесь, чтобы перейти по ссылке mclo.gs
minecraft-logs-upload = Загрузить на mclo.gs

account-sign-in = Вход в аккаунт

argument-presets-title-wrapper = Пресеты аргументов обёртки
argument-presets-title-game = Пресеты аргументов игры
argument-presets-title-java = Пресеты аргументов Java
no-argument-presets = Пресеты аргументов не найдены!

skin-viewer = Просмотр скина

kill-profile = Принудительно завершить { -profile }
kill-profile-text = Это принудительно завершит { -profile } и может ПОВРЕДИТЬ ДАННЫЕ, например сохранения миров. Используйте, только если { -profile } НЕ ОТВЕЧАЕТ!

update-checker = Проверка обновлений
update-checker-select-for-update = Выберите новые версии для скачивания

moved-to-trash = Перемещено в корзину!
