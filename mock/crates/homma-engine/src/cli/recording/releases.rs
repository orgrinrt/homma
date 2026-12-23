//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! What the recorder keeps of `release` and the groups under it.

use super::*;

/// A release verb that takes a level or a version.
macro_rules! aimed {
    ($command:ty, $ran:literal $(, $kind:ident $item:ty)*) => {
        impl Runs<$command, set![release::Release, Homma]> for Recorder {
            fn run<'a>(
                &mut self,
                args: Bound<'a, $command, set![release::Release, Homma]>,
            ) -> Seen {
                Seen {
                    ran:     $ran,
                    globals: above!(args),
                    held:    vec![$(held!(args, $kind $item)),*],
                    target:  Some(TargetArgs::from_held(
                        args.flag::<release::Level, _>(),
                        args.flag::<release::Version, _>(),
                    )),
                    #[cfg(feature = "search")]
                    search:  None,
                }
            }
        }
    };
}

/// A verb of `release auth`, which reads the group's `--no-browser` from above.
macro_rules! auth_verb {
    ($command:ty, $ran:literal $(, $item:ty)*) => {
        impl Runs<$command, set![auth::Auth, release::Release, Homma]> for Recorder {
            fn run<'a>(
                &mut self,
                args: Bound<'a, $command, set![auth::Auth, release::Release, Homma]>,
            ) -> Seen {
                Seen {
                    ran:     $ran,
                    globals: above!(args),
                    held:    vec![
                        (
                            <auth::NoBrowser as Flag>::LONG,
                            if args.above::<auth::NoBrowser, _>().get() {
                                vec![String::new()]
                            } else {
                                Vec::new()
                            },
                        ),
                        $(held!(args, word $item)),*
                    ],
                    target:  None,
                    #[cfg(feature = "search")]
                    search:  None,
                }
            }
        }
    };
}

/// A verb of `release versions`, which reads the group's `--manifest` from above.
macro_rules! versions_verb {
    ($command:ty, $ran:literal $(, $kind:ident $item:ty)*) => {
        impl Runs<$command, set![versions::Versions, release::Release, Homma]> for Recorder {
            fn run<'a>(
                &mut self,
                args: Bound<'a, $command, set![versions::Versions, release::Release, Homma]>,
            ) -> Seen {
                Seen {
                    ran:     $ran,
                    globals: above!(args),
                    held:    vec![
                        (
                            <versions::Manifest as Flag>::LONG,
                            one(args.above::<versions::Manifest, _>()),
                        ),
                        $(held!(args, $kind $item)),*
                    ],
                    target:  None,
                    #[cfg(feature = "search")]
                    search:  None,
                }
            }
        }
    };
}

records!(release::Release, [Homma], "release", handed shared::ToolVerb);
records!(release::Check, [release::Release, Homma], "release check", word release::Repo);
records!(
    release::Gate, [release::Release, Homma], "release gate", value release::Sha,
    switch release::Hook, value release::Post, switch release::Await, word release::Repo,
    words release::GitArgs
);
aimed!(release::Plan, "release plan", word release::Repo);
aimed!(
    release::Run, "release run", switch release::DryRun, switch release::NoAttach,
    word release::RunRepo
);
records!(release::Badges, [release::Release, Homma], "release badges", word release::BadgeRepo);

records!(auth::Auth, [release::Release, Homma], "release auth", switch auth::NoBrowser);
auth_verb!(auth::Status, "release auth status");
auth_verb!(auth::Fix, "release auth fix", auth::Registry);
auth_verb!(auth::Forget, "release auth forget", auth::Registry);
auth_verb!(
    auth::Expiry,
    "release auth expiry",
    auth::Registry,
    auth::Date
);
auth_verb!(auth::Token, "release auth token", auth::Registry);
auth_verb!(auth::Npmrc, "release auth npmrc");
auth_verb!(auth::Env, "release auth env");
auth_verb!(auth::Diagnose, "release auth diagnose", auth::Registry);

records!(
    versions::Versions, [release::Release, Homma], "release versions", switch versions::All,
    value versions::Manifest, word release::Repo
);
versions_verb!(versions::Plan, "release versions plan", word release::Repo);
versions_verb!(versions::Tag, "release versions tag", word release::Repo);
versions_verb!(versions::Retag, "release versions retag", switch versions::Apply, word versions::RetagRepo);

records!(estate::Estate, [release::Release, Homma], "release estate", value estate::Json);
records!(
    estate::Jumps,
    [estate::Estate, release::Release, Homma],
    "release estate jumps"
);
records!(
    estate::Missing,
    [estate::Estate, release::Release, Homma],
    "release estate missing"
);
