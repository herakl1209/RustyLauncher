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
per-page = на странице
sort-by = сортировка
yes = Да
no = Нет
error = Ошибка
please-wait = Подождите...
nothing = Ничего
always = Всегда
never = Никогда
scroll-to-start = Пролистать в начало
scroll-to-bottom = Пролистать в конец
change = Сменить
add = Добавить
preview = Предпросмотр
kill = Преостановить
path = Путь
name = Имя
checking = Проверка...
update = Обновить
left = Лево
right = Право
select-all = Выбрать всё
deselect-all = Убрать выбор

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

-skin-system = Ely.by
-content-store = Modrinth

search = Поиск...

navbar-profiles = { -profile(case: "plural", form: "uppercase") }
navbar-settings = Настройки
navbar-accounts = Аккаунты

inst-add = Создать профиль
inst-folder = Открыть папку { -profile(case: "genetive-plural") }
inst-loading = Загружаем { -profile(case: "plural", form: "lowercase") }...
inst-add-profiles = Добавить { -profile(case: "plural", form: "lowercase") }

inst-settings-title = Настройки { -profile(case: "genetive") } для { $name } - { $version }
inst-settings-back-title = Настройки { -profile(case: "genetive") }

inst-settings-minecraft-version = Версия Minecraft: { $version }
inst-settings-change-profile-name = Сменить имя { -profile(case: "genetive") }
inst-settings-use-ely-patch = Скачивать и использовать патч { -skin-system }
    .info = Патч нужен для того, чтобы менять скины Mojang на скины { -skin-system }.
inst-settings-use-ely-patch-with-ely-account = С аккаунтом { -skin-system }

inst-settings-open-mc-folder = Открыть папку Minecraft

inst-settings-mem-title = Настройки памяти
inst-settings-mem-min = Минимум
inst-settings-mem-max = Максимум

inst-settings-jvm-defaults = Загружать оптимизированные настройки
    .tooltip = Когда включено, использует самые оптимальные настройки Java для производительности.
inst-settings-jvm-title = Выбор Java
inst-settings-jvm-args-title = Кастомные аргументы Java
inst-settings-jvm-args-presets = Готовые аргументы Java...

inst-settings-savefail = Не удалось сохранить настройки { -profile(case: "genetive") }, ошибка: { $error }
inst-cache-update-fail = Не удалось обновить { -profile } { $name }, ошибка: { $error }

inst-settings-jvm-dialog-btn = Выбор Java...
inst-settings-jvm-dialog-input-placeholder = Поиск по версии...
inst-settings-jvm-dialog-title = Выбор Java
inst-settings-jvm-dialog-version = Версия

inst-settings-add-mods = Добавить { -mod(case: "genetive-plural") }...
inst-settings-add-resourcepacks = Добавить { -resourcepack(case: "genetive-plural") }...
inst-settings-add-shaderpacks = Добавить { -shaderpack(case: "plural") }...
inst-settings-check-for-updates = Проверить на обновления

inst-settings-launch-options-title = Параметры запуска
inst-settings-launch-options-wrapper-args-title = Кастомные аргументы-обёртки
inst-settings-launch-options-wrapper-args-presets = Готовые аргументы-обёртки...
inst-settings-launch-options-game-args-title = Кастомные аргументы Minecraft
inst-settings-launch-options-game-args-presets = Готовые аргументы Minecraft...
inst-settings-launch-options-real-time-logging = Логи в реальном времени

inst-move-to-trash-title = Переместить { -profile } в корзину
inst-move-to-trash-warning = Это переместит { -profile } в корзину (в том числе и его миры и их достижения, сохранённые сервера и прочие данные). Вы уверены?

inst-moved-to-trash = Успешно переместили { -profile } в корзину!

inst-creation-title = Создание { -profile(case: "genetive") }
inst-creation-manager = Менеджер { -profile(case: "genetive-plural") }
inst-creation-name = Имя { -profile(case: "genetive") }
inst-creation-name-input = Имя { -profile(case: "genetive") } ({ $version })
inst-creation-name-input-fallback = Имя { -profile(case: "genetive") }
inst-creation-pick-modloader-version = Выберите версию загрузчика { -mod(case: "genetive-plural") } здесь...
inst-creation-modloader-unsupported = Нету версий { $modloader } для { $version }.
inst-creation-version-not-selected = Выберите версию игры чтобы создать!
inst-creation-modloader-version-not-selected = Выберите версию загрузчика модов или переключитесь на Vanilla чтобы создать!
inst-creation-modloader-version = Версия загрузчика модов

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
inst-launch-toast-autoselecting = Выбираем Java { $major }...
inst-launch-toast-internalerr = Не удалось запустить Профиль. Внутренняя ошибка: { $error }.

modrinth-category-title = Категории
modrinth-unsupported-mod = Неподдерживаемые { -mod(case: "plural") }
modrinth-unsupported-resourcepack = Неподдерживаемые { -resourcepack(case: "plural") }
modrinth-unsupported-shader = Неподдерживаемые { -shaderpack(case: "plural") }
modrinth-unsupported-other = Неподдерживаемые { $other }
modrinth-no-ai = Нету ИИ
modrinth-select-category-placeholder = Добавить категорию

modrinth-pick-version = Выбрать версию

modrinth-version-add = Добавить в загрузки
modrinth-version-remove = Убрать из загрузок

modrinth-in-queue = [в очереди]
modrinth-installed = [установлено]
modrinth-items-in-queue = { $number } вещей в загрузках
modrinth-dont-ask-again = Не спрашивать снова

modrinth-select-mod = Выберите { -mod }
modrinth-select-resourcepack = Выберите { -resourcepack }
modrinth-select-shader = Выберите { -shaderpack }
modrinth-select-other = Выберите { $other }

# Здесь используем обычные key=value, ведь атрибуты - статичные, а в коде мы делаем match...

modrinth-show-unsupported-mod-tooltip = Показывает { -mod(case: "plural") } несовместимые с Вашей версией Minecraft. Из-за этого, мод может быть сломанным или вызывать вылеты.
modrinth-show-unsupported-resource-tooltip = Показывает { -resourcepack(case: "plural") } несовместимые с Вашей версией Minecraft. Из-за этого могут быть глюки с текстурами.
modrinth-show-unsupported-shader-tooltip = Показывает { -shaderpack(case: "plural") } несовместимые с Вашей версией Minecraft. Обычно, это мало на что влияет.

modrinth-index-downloads = Скачивания
modrinth-index-relevance = Популярность
modrinth-index-newest = Свежесть
modrinth-index-updated = Обновлённость
modrinth-index-follows = Подписчики

modrinth-icon-error-toast = Не удалось взять иконку в { -content-store }. Ошибка: { $error }.

http-cache-clearing = Очищаем диск-кэш...
http-cache-cleared = Успешно очистили диск-кэш!

offline-acc-title = Создание оффлайн аккаунта
offline-acc-user-input = Ник
offline-acc-allow-non-latin-characters = Разрешать нелатинские символы

offline-acc-toast-success = Успешно создали оффлайн аккаунт!

offline-acc-empty = Введите ник!
offline-acc-short = Ник не может быть короче { $min } символов!
offline-acc-non-latin-characters = Ник не может содержать нелатинские символы!

change-profile-name-title = Сменить имя { -profile(case: "genetive") }
change-profile-name-input = Новое имя
change-profile-name-toast = Успешно изменили имя { -profile(case: "genetive") }!

settings-general = Основные
settings-appearance = Внешний вид
settings-about = О приложении

settings-themes = Темы
settings-custom-themes = Кастомные темы

settings-sidebar-placement = Размещение боковой панели

settings-scale-factor = Масштаб
    .info = Это управляет масштабом всех окон приложения.

settings-mascot = Маскот
    .info = Это иконка, которая будет отображаться в нижнем левом углу.
    .placeholder = Выберите любимую иконку...

settings-language = Язык

settings-hardware-acceleration = Аппаратное ускорение
    .info = Использует видеокарту для более плавной работы лаунчера. Требуется перезапуск!

settings-automatic-java-download = Автоматически скачивать Java

settings-automatic-java-download-missing = Когда нужная Java не скачана

settings-link-dialog = Подтверждать открытие внешних ссылок
    .info = Действует только на странице { -content-store }.

settings-monospace-font = Моно-шрифт
    .info = Этот шрифт будет использоваться для отображения логов и ошибок лаунчера.
settings-monospace-font-picker = Выберите моно-шрифт...

settings-clear-cache = Очистить диск-кэш
    .info = Это очистит диск-кэш лаунчера. Может освободить чуть-чуть места на диске.

settings-about-version = Версия { $version }
settings-about-made-by = Сделано { $authors }
settings-about-open-logs-folder = Открыть папку логов

acc-add-offline = Добавить оффлайн аккаунт
offline = Оффлайн
acc-add = Добавить { $provider } аккаунт

acc-add-accounts = Добавить аккаунты

acc-make-primary = Сделать основным
acc-view-skin = Посмотреть скин

auth-toast-success = Успешно вошли c { $user }!
auth-toast-already-exists = Аккаунт { $user } уже добавлен!
auth-toast-cancel = Вход отменён.

dialog-error-settings-title = Не удалось загрузить настройки
dialog-error-themes-title = Не удалось загрузить тему
dialog-error-account-store-title = Не удалось загрузить/сохранить данные об аккаунтах
dialog-error-cache-title = Не удалось загрузить диск-кэш
dialog-error-inst-settings-title = Не удалось сохранить настройки { -profile(case: "genetive") }
dialog-error-inst-metadata-title = Не удалось сохранить метаданные { -profile(case: "genetive") }
dialog-error-rinth-download-task-title = Не удалось сохранить метаданные { -content-store } { -profile(case: "genetive") }
dialog-error-inst-creation-title = Не удалось создать { -profile }
dialog-error-account-title = Не удалось войти в аккаунт
dialog-error-download-entries-title = Не удалось подготовить скачивание
dialog-error-launching-profile-title = Не удалось запустить профиль
dialog-error-move-to-trash-title = Не удалось переместить { -profile } в корзину

try-save-settings = Не удалось сохранить настройки, ошибка: { $error }.
try-save-account-data = Не удалось сохранить данные об аккаунтах, ошибка: { $error }.

downloading-minecraft = Скачиваем Minecraft...
downloading-java = Скачиваем Java...
downloading-ely-patch = Скачиваем патч { -skin-system }...
downloading-authlib-injector = Скачиваем authlib-injector...
downloading-mod-modrinth = Скачиваем { -mod(case: "plural") } с { -content-store }...
downloading-resourcepack-modrinth = Скачиваем { -resourcepack(case: "plural") } с { -content-store }...
downloading-shaderpack-modrinth = Скачиваем { -shaderpack(case: "plural") } с { -content-store }...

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
log-window-title-stopped = Логи для { $instance } (Завершено)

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

open-link = Открыли ссылку, проверьте Ваш браузер!
clipboard-copied = Скопировано в буфер обмена!

link-open-warn = Сейчас вы перейдёте на ссылку { $link }. Вы уверены?
link-open-title = Открыть ссылку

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
image-operation-error = Ошибка действия с картинкой: { $error }.
http-date-error = Ошибка при парсинге даты http: { $error }.
system-time-error = Ошибка Системного Времени!! { $error }.
move-to-trash-error = Ошибка при передвижении в корзину: { $error }.
tokio-join-error = Ошибка при соединении tokio: { $error }.

no-file-picked-error = Не выбран файл!

title-instance-settings = Настройки { -profile(case: "genetive") }

title-modrinth-mods = { -mod(case: "plural", form: "uppercase") } { -content-store }
title-modrinth-resourcepacks = { -resourcepack(case: "plural", form: "uppercase") } { -content-store }
title-modrinth-shaderpacks = { -shaderpack(case: "plural", form: "uppercase") } { -content-store }
title-modrinth = { -content-store }

title-logs = Логи { $name }
title-logs-exited = Логи { $name } (Завершено)

minecraft-logs-uploaded = Minecraft логи загружены
minecraft-logs-uploaded-link = Нажмите сюда, чтобы перейти на ссылку mclo.gs
minecraft-logs-upload = Загрузить на mclo.gs

account-sign-in = Войти в аккаунт

argument-presets-title-wrapper = Готовые аргументы-обёртки
argument-presets-title-game = Готовые аргументы Minecraft
argument-presets-title-java = Готовые аргументы Java
no-argument-presets = Не найдены готовые аргументы!

skin-viewer = Просматриватель скина

kill-profile = Преостановить { -profile }
kill-profile-text = Это преостановит { -profile } и возможно ПОВРЕДИТ ДАННЫЕ, как сейвы миров. Используйте это, только если { -profile } НЕ ОТВЕЧАЕТ!

update-checker = Проверка обновлений
update-checker-select-for-update = Выберите новые версии на скачивание

moved-to-trash = Успешно переместили в корзину!
