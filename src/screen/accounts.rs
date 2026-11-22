use std::collections::HashMap;

use iced::{
    Center, Fill,
    Length::Fit,
    Widget,
    widget::{button, center, column, container, image, popover, row, scrollable, space, text},
};
use sweeten::widget::drag::DragEvent;
use uuid::Uuid;

use crate::{
    accounts::{AccountData, NEW_HEAD_HEIGHT, NEW_HEAD_WIDTH},
    action::Action,
    fl,
    icons::{self, Icon},
    settings::SidebarPlacement,
    stylefns::{
        ITEM_PADDING, ITEM_SPACING, PAGE_PADDING, PAIR_SPACING, SCROLLABLE_SPACING,
        SECONDARY_TEXT_SIZE, TOOLTIP_GAP, TOOLTIP_PADDING, sidebar_button,
    },
    themes::{SillyIcon, display_silly_icon},
};

pub struct Accounts(pub Option<Uuid>);

#[derive(Debug, Clone)]
pub enum Message {
    PopAccountMenu(Uuid),
    CloseAccountMenu,
    AccountAction(AccountAction),
    OpenOfflineAccountCreation,
    SigninWithEly,
    Reorder(DragEvent),
}

#[derive(Debug, Clone)]
pub enum AccountAction {
    MakePrimary,
    ViewSkin,
    Delete,
}

pub enum Instruction {
    OpenOfflineAccountCreation,
    SigninWithEly,
    ViewSkin(Uuid),
}

impl Accounts {
    pub fn new() -> Self {
        Self(None)
    }

    pub fn update(
        &mut self,
        msg: Message,
        account_data: &mut AccountData,
    ) -> Action<Instruction, Message> {
        match msg {
            Message::PopAccountMenu(uuid) => {
                self.0 = Some(uuid);
            }
            Message::CloseAccountMenu => {
                self.0 = None;
            }
            Message::AccountAction(action) => {
                let Some(uuid) = self.0.take() else {
                    return Action::none();
                };

                match action {
                    AccountAction::MakePrimary => {
                        account_data.primary_account = Some(uuid);
                    }
                    AccountAction::ViewSkin => {
                        return Action::instruction(Instruction::ViewSkin(uuid));
                    }
                    AccountAction::Delete => {
                        if let Some(primary_uuid) = account_data.primary_account.as_ref()
                            && *primary_uuid == uuid
                        {
                            account_data.primary_account = None;
                        };

                        account_data.accounts.shift_remove(&uuid);
                    }
                }
            }
            Message::OpenOfflineAccountCreation => {
                return Action::instruction(Instruction::OpenOfflineAccountCreation);
            }
            Message::SigninWithEly => {
                return Action::instruction(Instruction::SigninWithEly);
            }
            Message::Reorder(drag_event) => match drag_event {
                DragEvent::Dropped {
                    index,
                    target_index,
                } => {
                    if index < account_data.accounts.len()
                        && target_index < account_data.accounts.len()
                    {
                        account_data.accounts.move_index(index, target_index)
                    };
                }
                _ => {}
            },
        }
        Action::none()
    }

    pub fn title(&self) -> String {
        fl!("navbar-accounts")
    }

    pub fn view<'a>(
        &self,
        account_data: &'a AccountData,
        account_skins: &'a HashMap<Uuid, image::Handle>,
        sidebar_placement: SidebarPlacement,
    ) -> impl Widget<Message> {
        let popover_btn = |icon: Icon, txt: String| {
            button(
                row![
                    icon.view(),
                    text(txt)
                        .wrapping(text::Wrapping::WordOrGlyph)
                        .ellipsis(text::Ellipsis::Middle)
                ]
                .spacing(PAIR_SPACING)
                .align_y(Center),
            )
            .style(button::text)
            .width(Fill)
            .height(Fit.max(48))
        };

        if !account_data.accounts.is_empty() {
            scrollable(
                sweeten::column(account_data.accounts.iter().map(|(uuid, account)| {
                    let is_primary = account_data
                        .primary_account
                        .is_some_and(|primary_uuid| primary_uuid == *uuid);

                    let is_popped = self.0.is_some_and(|open_uuid| open_uuid == *uuid);

                    container(
                        row![
                            if let Some(skin) = account_skins.get(&uuid) {
                                image(skin)
                                    .width(NEW_HEAD_WIDTH)
                                    .height(NEW_HEAD_HEIGHT)
                                    .boxed()
                            } else {
                                icons::user().size(NEW_HEAD_WIDTH as f32).view().boxed()
                            },
                            column![
                                text(&account.username),
                                text(account.method.to_string())
                                    .size(SECONDARY_TEXT_SIZE)
                                    .style(text::secondary)
                            ]
                            .width(Fill)
                            .spacing(PAIR_SPACING),
                            popover(
                                button(icons::dots_vertical().view())
                                    .on_press(if !is_popped {
                                        Message::PopAccountMenu(*uuid)
                                    } else {
                                        Message::CloseAccountMenu
                                    })
                                    .style(button::text),
                                is_popped.then(|| {
                                    container(
                                        scrollable(
                                            column![
                                                popover_btn(icons::star(), fl!("acc-make-primary"))
                                                    .on_press(AccountAction::MakePrimary),
                                                popover_btn(icons::image(), fl!("acc-view-skin"))
                                                    .on_press_maybe(
                                                        account_skins
                                                            .contains_key(&uuid)
                                                            .then_some(AccountAction::ViewSkin)
                                                    ),
                                                popover_btn(icons::delete(), fl!("delete"))
                                                    .on_press(AccountAction::Delete),
                                            ]
                                            .spacing(ITEM_SPACING),
                                        )
                                        .spacing(SCROLLABLE_SPACING)
                                        .map(Message::AccountAction),
                                    )
                                    .padding(TOOLTIP_PADDING)
                                    .style(container::bordered_box)
                                    .width(150)
                                }),
                            )
                            .on_close(Message::CloseAccountMenu)
                            .gap(TOOLTIP_GAP)
                            .position(popover::Position::Bottom)
                        ]
                        .padding(ITEM_PADDING)
                        .spacing(ITEM_SPACING)
                        .align_y(Center),
                    )
                    .width(Fill)
                    .style({
                        if is_primary {
                            container::rounded_box
                        } else {
                            container::bordered_box
                        }
                    })
                }))
                .spacing(ITEM_SPACING)
                .padding(PAGE_PADDING)
                .on_drag(Message::Reorder)
                .style(|theme: &iced::Theme| sweeten::widget::column::Style {
                    scale: 1.1,
                    ..sweeten::widget::column::default(theme)
                }),
            )
            .spacing(SCROLLABLE_SPACING)
            .boxed()
        } else {
            center(
                row![
                    (sidebar_placement == SidebarPlacement::Left)
                        .then(|| icons::left_point().view_secondary()),
                    text(fl!("acc-add-accounts")).style(text::secondary),
                    (sidebar_placement == SidebarPlacement::Right)
                        .then(|| icons::right_point().view_secondary())
                ]
                .spacing(PAIR_SPACING)
                .align_y(Center),
            )
            .boxed()
        }
    }

    pub fn sidebar(&self, silly_icon: &Option<SillyIcon>) -> impl Widget<Message> {
        column![
            sidebar_button(icons::plus(), fl!("acc-add", provider = "Ely.by"), false)
                .on_press(Message::SigninWithEly),
            sidebar_button(icons::plus(), fl!("acc-add-offline"), false)
                .on_press(Message::OpenOfflineAccountCreation),
            space::vertical(),
            display_silly_icon(silly_icon)
        ]
        .spacing(ITEM_SPACING)
        .align_x(Center)
    }
}
