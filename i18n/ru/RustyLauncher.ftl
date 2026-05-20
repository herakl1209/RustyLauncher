refresh = Обновить
create = Создать
cancel = Отменить
loading = Загрузка...
close = Закрыть
show-details = Подробнее
delete = Удалить
back = Назад
check = Проверить
or = ИЛИ
go-to-bottom = Пролистать вверх
go-to-top = Пролистать вниз
width = Ширина
height = Длина
enabled = Включено
performance = Производительность
something-went-wrong = Что-то пошло не так...
no-search-results = Пока что здесь ничего нет.
per-page = на странице
sort-by = сортировать по
yes = Да
no = Нет

java = Джава
search = Поиск...
search-and-enter = Введите ваш поиск и нажмите Enter...
watermelon = Арбуз.

navbar-instances = Профили
navbar-settings = Настройки
navbar-accounts = Аккаунты

inst-add = Создать профиль
inst-folder = Открыть папку Профилей
inst-zero = У Вас ещё нету ни одного Профиля! Нажмите кнопку Добавить Профиль чтобы начать.
inst-loading = Загружаем Профили...

inst-settings-title = Настройки Профиля для { $value }
inst-settings-back-title = Настройки Профиля

inst-settings-open-mc-folder = Открыть папку .minecraft

inst-settings-mem-title = Настройки памяти
inst-settings-mem-min = Минимум
inst-settings-mem-max = Максимум

inst-settings-jvm-loading = Загружаем системные установки Джавы...
inst-settings-jvm-zero = Джава не установлена на вашей системе, она будет автоматически установлена при скачивании Профиля.
inst-settings-jvm-defaults = Оптимизированные настройки
inst-settings-jvm-defaults-tooltip = Пробует использовать оптимизированные настройки Моджанг ИЛИ выбрать оптимальные GC настройки для версии Джавы.
inst-settings-jvm-term = Логи в реальном времени
inst-settings-jvm-term-line = Лимит линий логов
inst-settings-jvm-title = Установки Джавы
inst-settings-jvm-custom-path = Введите путь к Джаве здесь...
inst-settings-jvm-custom-note = Если ваша Джава не отображается здесь, то вы можете ввести свой путь к Джаве.
inst-settings-jvm-arg-title = Аргументы Джава

inst-settings-jvm-check-title = Результаты проверки Джавы
inst-settings-jvm-check = { $kind ->
    [success] Эта Джава работает исправно!
    [pathnone] Путь, введённый Вами не существует.
    [invalid] Исполняемое вернуло неисправные данные при тестировании.
   *[unknown] Неизвестные результаты :(
}

inst-settings-savefail = Не удалось сохранить настройки Профиля, ошибка: { $error }

inst-settings-jvm-btn-title = Джава { $major }
inst-settings-jvm-tooltip =
    Версия: { $version }
    Вендор: { $vendor }
    Путь: { $path }

inst-settings-launch-options-title = Параметры запуска
inst-settings-launch-options-window-size = Размер окна
inst-settings-launch-options-mangohud = Использовать MangoHud
inst-settings-launch-options-mangohud-tooltip = Пробует включить MangoHud поверх Майнкрафта. Для этого нужно чтобы MangoHud был глобально установлен на вашей Linux системе.
inst-settings-launch-options-gamemode = Использовать Gamemode
inst-settings-launch-options-gamemode-tooltip = Пробует включить Gamemode. Для этого нужно чтобы Gamemode был глобально установлен на вашей Linux системе.
inst-settings-launch-options-arg-title = Аргументы игры

inst-delete-title = Удалить профиль
inst-delete-msg = Это удалит все МИРЫ, МОДЫ, ШЕЙДЕРПАКИ, РЕСУРСПАКИ и ДРУГИЕ ДАННЫЕ. Вы уверены?
inst-delete-success = Успешно удалён Профиль!
inst-delete-btn = Удалить (доступно через { $seconds })

inst-delete-fail = Не удалось удалить профиль, ошибка: { $error }

inst-creation-title = Создание Профиля
inst-creation-manager = Менеджер профилей
inst-creation-name = Имя профиля
inst-creation-modlnotsupported = { $version } (не поддерживается Вашим загрузчиком модов!)
inst-creation-name-input = Введите имя Профиля здесь...
inst-creation-pick-modloader-version = Выберите версию загрузчика модов здесь...

inst-creation-err = { $kind ->
    [empty] Имя профиля не может быть пустым!
    [long] Имя профиля не может быть длинее 255 букв!
    [reserved] Имя профиля заблокировано Вашей операционной системой!
    [nover] Не выбрана Версия!
    [taken] Это имя Профиля уже занято!
   *[unknown] Непонятная ошибка
}

inst-creation-toast-success = Успешно создали Профиль!
inst-creation-toast-manifest = Не удалось загрузить версии, ошибка: { $error }
inst-creation-toast-creation = Не удалось создать Профиль, ошибка: { $error }

version-type = { $kind ->
   *[release] Релиз
    [snapshot] Снапшот
    [beta] Бета
    [alpha] Альфа
}

version-type-desc = { $kind ->
   *[release] Стабильные версии Майнкрафта. Рекоммендовано.
    [snapshot] Нестабильные релизы Майнкрафта чтобы проверить самые последние обновления.
    [beta] Бета версии Майнкрафта, до версии 1.0 но после альфы.
    [alpha] Самые ранние версии майнкрафта.
}

modloader-desc = { $loader ->
   *[vanilla] Обычный Майнкрафт.
    [fabric] Самый популярный вариант для новых версий. Очень хорошо работает на слабых ПК, используется многими оптимизационными модами.
    [quilt] Форк Fabric с дополнительными фишками.
    [neoforge] Современная алтернатива Forge. Обычно поддерживает моды Forge но это не гарантировано.
    [forge] Самый старый загрузчик модов с самым большим количеством модов и покрытием версий.
}

inst-launch-toast-noacc = Не выбран аккаунт!
inst-launch-toast-noselectedacc = Выберите аккаунт!
inst-launch-toast-nojvm = Не найдена подходящая Джава для этой версии :(
inst-launch-toast-nover = Не удалось загрузить информацию о версии, ошибка: { $error }.
inst-launch-toast-autoselecting = Выбираем Джаву { $major }...
inst-launch-toast-accrefresh = Обновляем Майкрософт аккаунт, пожалуйста подождите..
inst-launch-toast-internalerr = Не удалось запустить Профиль. Внутренняя ошибка: { $error }.

modrinth-search-type-title = Ищем...
modrinth-category-title = Категории
modrinth-show-unsupported = Показывать не поддержанные
modrinth-show-unsupported-tooltip = { $kind ->
   *[mod] Показывает моды которые не поддерживают вашу версию Майнкрафта. Это может быть очень багованым, или в некоторых случаях ломать игру.
    [resourcepack] Показывает ресурспаки которые не поддерживают вашу версию Майнкрафта. Обычно, это не очень сильно влияет, но иногда это может сделать текстуры очень забаговаными/незаконченными.
    [shaderpack] Показывает шейдеры которые не поддерживают вашу версию Майнкрафта. Обычно, это не влияет ни на что.
}
modrinth-index = { $kind ->
   *[downloads] Скачиваниям
    [relevance] Популярности
    [newest] Свежести
    [updated] Недавно обновлённым
    [follows] Подписчикам
}
modrinth-icon-error-toast = Не удалось загрузить иконку. Ошибка: { $error }.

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
settings-about = О приложении

settings-themes = Темы
settings-theme-picker = Выберите Вашу любимую тему...
settings-theme-import = + Импортировать тему

settings-mascot = Маскот
settings-mascot-picker = Выберите Вашего любимого маскота здесь...

settings-language = Язык
settings-language-picker = Выберите Ваш язык здесь...

settings-logging = Шрифт логов
settings-logging-picker = Выберите свой любимый шрифт для логов...

settings-danger = Опасные кнопки снизу!
settings-reset = Сбросить настройки до заводских
settings-reset-accounts = Удалить данные об аккаунтах

settings-about-logs = Открыть папку логов
settings-about-git = Git репозиторий на Codeberg
settings-about-iced = Iced версия { $version }

acc-add-offline = Добавить оффлайн аккаунт
acc-add = Добавить { $provider } аккаунт

acc-manager = Менеджер аккаунтов
acc-oauth-sub = Нажмите этот текст, и введите код: { $code }
acc-oauth-title = Войти
acc-updating = Возобновляем данные об аккаунтах...

dialogs-setting-reset-confirm = Это сбросит все настройки до заводских. Вы уверены?
dialogs-account-reset-confirm = Это удалит все данные об аккаунтах. Вы уверены?
dialogs-inst-kill-confirm = Это ОСТАНОВИТ Профиль, и возможно ПОВРЕДИТ сохранению миров. Используйте это только, когда Профиль ЗАВИС!

dialogs-setting-reset = Успешно сбросили настройки до заводских.
dialogs-account-reset = Успешно удалили все данные об аккаунтах.

auth-toast-success = Успешно вошли в { $user }!
auth-toast-code = Не удалось войти. Не удалось получить код устройства.
auth-toast-invalid-code = Не удалось войти. Получены некорректные данные от запроса кода устройства.
auth-toast-code-edge = Не удалось войти. Внутренняя ошибка во время запроса кода устройства: { $error }
auth-toast-polling = Не удалось войти. Не удалось получить токен.
auth-toast-invalid-polling = Не удалось войти. Получены некорректные данные от запроса токена.
auth-toast-polling-edge = Не удалось войти. Внутренняя ошибка во время запроса токена: { $error }
auth-toast-info = Не удалось войти. Не удалось получить информацию об аккаунте.
auth-toast-invalid-info = Не удалось войти. Получены некорректные данные от запроса информации о аккаунте.
auth-toast-info-edge = Не удалось зайти. Внутренняя ошибка от запроса информации о аккаунте: { $error }
auth-toast-cancel = Вход отменён.

io-conversion = Не удалось превратить { $file } в JSON/TOML. Приложение возможно будет работать некорректно.
io-read = Не удалось прочитать { $file }. Приложение может работать некорректно.

io-startup-error = { $kind ->
   *[settings] Не удалось загрузить настройки
   [account-store] Не удалось загрузить аккаунты
   [themes] Не удалось загрузить тему
}

try-save-settings = Не удалось сохранить настройки, ошибка: { $error }.
try-save-account-data = Не удалось сохранить данные об аккаунтах, ошибка: { $error }.

download-progress-title = Скачиваем { $name }...
download-progress-type = { $kind ->
    [lib] библиотеки
    [assets] текстуры
    [auth] система скинов
    [client] клиент
   *[fallback] я не знаю
}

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
   *[manifest] Запускаем скачивание Майнкрафта...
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

mc-terms = { $term ->
   *[mods] { $number ->
        [one] Мод
       *[other] Моды
    }
    [resource] { $number ->
        [one] Ресурспак
       *[other] Ресурспаки
    }
    [shader] { $number ->
        [one] Шейдерпак
       *[other] Шейдерпаки
    }
}

open-link = Открыли ссылку, проверьте Ваш браузер!
link-open-warn = Сейчас вы перейдёте на ссылку { $link }. Вы уверены?
link-open-title = Открыть ссылку