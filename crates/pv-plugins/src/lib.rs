//! `pv-plugins`: built-in PhoenixVencord plugins implemented from scratch,
//! preserving upstream Vencord (`../Vencord/src/plugins/`) semantics and
//! GPL-3.0-or-later licensing.

pub mod anonymise_file_names;
pub mod clear_urls;
pub mod custom_rpc;
pub mod experiments;
pub mod fake_nitro;
pub mod game_activity_toggle;
pub mod ignore_activities;
pub mod message_logger;
pub mod no_profile_themes;
pub mod no_reply_mention;
pub mod no_track;
pub mod relationship_notifier;
pub mod send_timestamps;
pub mod show_hidden_channels;
pub mod silent_message_toggle;
pub mod silent_typing;
pub mod text_replace;
pub mod unindent;

use pv_core::Plugin;

pub fn builtin_plugins() -> Vec<Box<dyn Plugin>> {
    vec![
        Box::new(no_track::NoTrack),
        Box::new(silent_typing::SilentTyping),
        Box::new(unindent::Unindent),
        Box::new(message_logger::MessageLogger),
        Box::new(no_reply_mention::NoReplyMention),
        Box::new(clear_urls::ClearUrls),
        Box::new(send_timestamps::SendTimestamps),
        Box::new(anonymise_file_names::AnonymiseFileNames),
        Box::new(text_replace::TextReplace),
        Box::new(silent_message_toggle::SilentMessageToggle),
        Box::new(game_activity_toggle::GameActivityToggle),
        Box::new(relationship_notifier::RelationshipNotifier),
        Box::new(fake_nitro::FakeNitro),
        Box::new(experiments::Experiments),
        Box::new(custom_rpc::CustomRpc),
        Box::new(show_hidden_channels::ShowHiddenChannels),
        Box::new(no_profile_themes::NoProfileThemes),
        Box::new(ignore_activities::IgnoreActivities),
    ]
}
