//! `pv-plugins`: built-in PhoenixVencord plugins implemented from scratch,
//! preserving upstream Vencord (`../Vencord/src/plugins/`) semantics and
//! GPL-3.0-or-later licensing.

pub mod always_animate;
pub mod anonymise_file_names;
pub mod auto_dnd_while_playing;
pub mod clear_urls;
pub mod copy_user_urls;
pub mod custom_commands;
pub mod custom_idle;
pub mod custom_rpc;
pub mod disable_call_idle;
pub mod entity_cache;
pub mod experiments;
pub mod fake_nitro;
pub mod fake_profile_themes;
pub mod fix_images_quality;
pub mod force_owner_crown;
pub mod game_activity_toggle;
pub mod hide_attachments;
pub mod i18n;
pub mod i_love_spam;
pub mod ignore_activities;
pub mod message_logger;
pub mod new_guild_settings;
pub mod no_blocked_messages;
pub mod no_onboarding_delay;
pub mod no_pending_count;
pub mod no_profile_themes;
pub mod no_reply_mention;
pub mod no_server_emojis;
pub mod no_track;
pub mod no_typing_animation;
pub mod one_ping_per_dm;
pub mod pause_invites_forever;
pub mod relationship_notifier;
pub mod replace_google_search;
pub mod reverse_image_search;
pub mod send_timestamps;
pub mod show_hidden_channels;
pub mod silent_message_toggle;
pub mod silent_typing;
pub mod spotify_crack;
pub mod streamer_mode_on_stream;
pub mod super_reaction_tweaks;
pub mod text_replace;
pub mod unindent;
pub mod unsuppress_embeds;
pub mod valid_reply;
pub mod valid_user;
pub mod view_icons;
pub mod view_raw;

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
        Box::new(no_blocked_messages::NoBlockedMessages),
        Box::new(fake_profile_themes::FakeProfileThemes),
        Box::new(no_server_emojis::NoServerEmojis),
        Box::new(unsuppress_embeds::UnsuppressEmbeds),
        Box::new(no_pending_count::NoPendingCount),
        Box::new(disable_call_idle::DisableCallIdle),
        Box::new(i_love_spam::ILoveSpam),
        Box::new(auto_dnd_while_playing::AutoDndWhilePlaying),
        Box::new(super_reaction_tweaks::SuperReactionTweaks),
        Box::new(hide_attachments::HideAttachments),
        Box::new(fix_images_quality::FixImagesQuality),
        Box::new(custom_commands::CustomCommands),
        Box::new(one_ping_per_dm::OnePingPerDM),
        Box::new(no_typing_animation::NoTypingAnimation),
        Box::new(valid_reply::ValidReply),
        Box::new(no_onboarding_delay::NoOnboardingDelay),
        Box::new(always_animate::AlwaysAnimate),
        Box::new(custom_idle::CustomIdle),
        Box::new(new_guild_settings::NewGuildSettings),
        Box::new(force_owner_crown::ForceOwnerCrown),
        Box::new(pause_invites_forever::PauseInvitesForever),
        Box::new(spotify_crack::SpotifyCrack),
        Box::new(streamer_mode_on_stream::StreamerModeOnStream),
        Box::new(copy_user_urls::CopyUserUrls),
        Box::new(view_raw::ViewRaw),
        Box::new(view_icons::ViewIcons),
        Box::new(valid_user::ValidUser),
        Box::new(reverse_image_search::ReverseImageSearch),
        Box::new(replace_google_search::ReplaceGoogleSearch),
    ]
}

/// Shared default configuration used by both the launcher-generated
/// `config.toml` and the loader fallback. Starts with no optional plugins enabled.
pub fn default_config() -> pv_core::Config {
    pv_core::Config::default()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_config_enables_no_plugins() {
        let cfg = default_config();
        assert!(cfg.plugins.is_empty());
        for p in builtin_plugins() {
            let meta = p.meta();
            assert_eq!(cfg.is_enabled(meta.id, meta.required), meta.required);
        }
    }
}
