//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! `seat` and `surface`.

use std::path::Path;

use anyhow::Result;
use homma_core::Config;
use kolli::{Bound, Runs, set};

use super::{given, handed, owned, path, value, word};
use crate::cli::shared::ToolVerb;
use crate::cli::{self, Homma, LineFormat};
use crate::cmd::unfit::Unfit;
use crate::cmd::{Engine, Globals, Outcome, config_path, load_config, org, seat, surface};

impl Runs<cli::seat::Seat, set![Homma]> for Engine {
    fn run<'a>(&mut self, args: Bound<'a, cli::seat::Seat, set![Homma]>) -> Result<Outcome> {
        let g = globals!(self, args);
        handed(&g, "seat", args.operand::<ToolVerb, _>())
    }
}

/// The manifest every seat verb reads, and the config loaded from it.
fn loaded(g: &Globals) -> Result<(Config, std::path::PathBuf)> {
    Ok((load_config(g)?, config_path(g)))
}

impl Runs<cli::seat::Bind, set![cli::seat::Seat, Homma]> for Engine {
    fn run<'a>(
        &mut self,
        args: Bound<'a, cli::seat::Bind, set![cli::seat::Seat, Homma]>,
    ) -> Result<Outcome> {
        let g = globals!(self, args);
        let (cfg, manifest) = loaded(&g)?;
        let ws = org::load(&manifest)?;
        seat::bind(
            &cfg,
            &manifest,
            &ws,
            word(args.flag::<cli::seat::BindRole, _>()),
        )
    }
}

impl Runs<cli::seat::Check, set![cli::seat::Seat, Homma]> for Engine {
    fn run<'a>(
        &mut self,
        args: Bound<'a, cli::seat::Check, set![cli::seat::Seat, Homma]>,
    ) -> Result<Outcome> {
        let g = globals!(self, args);
        let names = owned(args.operand::<cli::seat::Names, _>().iter());
        let (cfg, manifest) = loaded(&g)?;
        let ws = org::load(&manifest)?;
        seat::check(&cfg, &manifest, &ws, &names)
    }
}

impl Runs<cli::seat::MayDispatch, set![cli::seat::Seat, Homma]> for Engine {
    fn run<'a>(
        &mut self,
        args: Bound<'a, cli::seat::MayDispatch, set![cli::seat::Seat, Homma]>,
    ) -> Result<Outcome> {
        let g = globals!(self, args);
        let class = given(args.operand::<cli::seat::Class, _>(), "class")?;
        let (cfg, manifest) = loaded(&g)?;
        let ws = org::load(&manifest)?;
        seat::may_dispatch(&cfg, &manifest, &ws, class)
    }
}

impl Runs<cli::seat::Denied, set![cli::seat::Seat, Homma]> for Engine {
    fn run<'a>(
        &mut self,
        args: Bound<'a, cli::seat::Denied, set![cli::seat::Seat, Homma]>,
    ) -> Result<Outcome> {
        let g = globals!(self, args);
        let cfg = load_config(&g)?;
        seat::denied(&cfg, &mut std::io::stdin().lock())
    }
}

impl Runs<cli::seat::Identity, set![cli::seat::Seat, Homma]> for Engine {
    fn run<'a>(
        &mut self,
        args: Bound<'a, cli::seat::Identity, set![cli::seat::Seat, Homma]>,
    ) -> Result<Outcome> {
        let g = globals!(self, args);
        let (cfg, manifest) = loaded(&g)?;
        seat::identity(
            &cfg,
            &manifest,
            g.dir.as_deref(),
            args.flag::<cli::seat::Address, _>().get(),
        )
    }
}

impl Runs<cli::seat::Offered, set![cli::seat::Seat, Homma]> for Engine {
    fn run<'a>(
        &mut self,
        args: Bound<'a, cli::seat::Offered, set![cli::seat::Seat, Homma]>,
    ) -> Result<Outcome> {
        let g = globals!(self, args);
        let format = value(args.flag::<cli::seat::Format, _>()).unwrap_or(LineFormat::Text);
        let (cfg, manifest) = loaded(&g)?;
        let ws = org::load(&manifest)?;
        seat::offered(
            &cfg,
            &manifest,
            &ws,
            word(args.operand::<cli::seat::Id, _>()),
            args.flag::<cli::seat::DeniedOnly, _>().get(),
            format,
        )
    }
}

impl Runs<cli::seat::Given, set![cli::seat::Seat, Homma]> for Engine {
    fn run<'a>(
        &mut self,
        args: Bound<'a, cli::seat::Given, set![cli::seat::Seat, Homma]>,
    ) -> Result<Outcome> {
        let g = globals!(self, args);
        let format = value(args.flag::<cli::seat::Format, _>()).unwrap_or(LineFormat::Text);
        let against = path(args.flag::<cli::seat::Against, _>());
        let list = path(args.flag::<cli::seat::KeyList, _>());
        crate::cmd::unfit::only_with((list.is_some(), "--list"), (against.is_some(), "--against"))?;
        let (cfg, manifest) = loaded(&g)?;
        let ws = org::load(&manifest)?;
        let mut out = surface::Printer::new(format);
        let outcome = seat::given(
            &cfg,
            &manifest,
            &ws,
            word(args.operand::<cli::seat::Id, _>()),
            against.as_deref(),
            list.as_deref(),
            &mut out,
        );
        out.print()?;
        outcome
    }
}

/// A surface verb: its lines printed by the group's `--format`, whatever it says of them.
fn printed(
    g: &Globals,
    format: Option<LineFormat>,
    body: impl FnOnce(&Config, &Path, &mut surface::Printer) -> Result<Outcome>,
) -> Result<Outcome> {
    let (cfg, manifest) = loaded(g)?;
    let mut out = surface::Printer::new(format.unwrap_or(LineFormat::Text));
    let outcome = body(&cfg, &manifest, &mut out);
    out.print()?;
    outcome
}

impl Runs<cli::surface::Surface, set![Homma]> for Engine {
    fn run<'a>(&mut self, args: Bound<'a, cli::surface::Surface, set![Homma]>) -> Result<Outcome> {
        let g = globals!(self, args);
        let words: &[&str] = args.operand::<ToolVerb, _>();
        if !words.is_empty() && value(args.flag::<cli::surface::Format, _>()).is_some() {
            return Err(Unfit::HandedOn("--format").into());
        }
        handed(&g, "surface", words)
    }
}

/// The `--format` of `surface`, read from above by a verb under it.
macro_rules! format_above {
    ($args:ident) => {
        value($args.above::<cli::surface::Format, _>())
    };
}

impl Runs<cli::surface::Guarded, set![cli::surface::Surface, Homma]> for Engine {
    fn run<'a>(
        &mut self,
        args: Bound<'a, cli::surface::Guarded, set![cli::surface::Surface, Homma]>,
    ) -> Result<Outcome> {
        let g = globals!(self, args);
        printed(&g, format_above!(args), |cfg, _, out| {
            surface::guarded(cfg, out)
        })
    }
}

impl Runs<cli::surface::Show, set![cli::surface::Surface, Homma]> for Engine {
    fn run<'a>(
        &mut self,
        args: Bound<'a, cli::surface::Show, set![cli::surface::Surface, Homma]>,
    ) -> Result<Outcome> {
        let g = globals!(self, args);
        let key = word(args.operand::<cli::surface::Key, _>());
        printed(&g, format_above!(args), |cfg, manifest, out| {
            surface::show(cfg, manifest, key, out)
        })
    }
}

impl Runs<cli::surface::ByHand, set![cli::surface::Surface, Homma]> for Engine {
    fn run<'a>(
        &mut self,
        args: Bound<'a, cli::surface::ByHand, set![cli::surface::Surface, Homma]>,
    ) -> Result<Outcome> {
        let g = globals!(self, args);
        printed(&g, format_above!(args), surface::by_hand)
    }
}

impl Runs<cli::surface::Write, set![cli::surface::Surface, Homma]> for Engine {
    fn run<'a>(
        &mut self,
        args: Bound<'a, cli::surface::Write, set![cli::surface::Surface, Homma]>,
    ) -> Result<Outcome> {
        let g = globals!(self, args);
        printed(&g, format_above!(args), surface::write)
    }
}

impl Runs<cli::surface::Check, set![cli::surface::Surface, Homma]> for Engine {
    fn run<'a>(
        &mut self,
        args: Bound<'a, cli::surface::Check, set![cli::surface::Surface, Homma]>,
    ) -> Result<Outcome> {
        let g = globals!(self, args);
        printed(&g, format_above!(args), surface::check)
    }
}

impl Runs<cli::surface::Put, set![cli::surface::Surface, Homma]> for Engine {
    fn run<'a>(
        &mut self,
        args: Bound<'a, cli::surface::Put, set![cli::surface::Surface, Homma]>,
    ) -> Result<Outcome> {
        let g = globals!(self, args);
        let key = given(args.operand::<cli::surface::PutKey, _>(), "key")?;
        printed(&g, format_above!(args), |cfg, manifest, out| {
            surface::put(cfg, manifest, key, out)
        })
    }
}

impl Runs<cli::surface::Unlisted, set![cli::surface::Surface, Homma]> for Engine {
    fn run<'a>(
        &mut self,
        args: Bound<'a, cli::surface::Unlisted, set![cli::surface::Surface, Homma]>,
    ) -> Result<Outcome> {
        let g = globals!(self, args);
        let list = given(args.operand::<cli::surface::KeyList, _>(), "list")?;
        let host = word(args.flag::<cli::surface::Host, _>());
        printed(&g, format_above!(args), |cfg, manifest, out| {
            surface::unlisted(cfg, manifest, Path::new(list), host, out)
        })
    }
}

impl Runs<cli::surface::Changes, set![cli::surface::Surface, Homma]> for Engine {
    fn run<'a>(
        &mut self,
        args: Bound<'a, cli::surface::Changes, set![cli::surface::Surface, Homma]>,
    ) -> Result<Outcome> {
        let g = globals!(self, args);
        let range = word(args.operand::<cli::surface::Range, _>());
        let check = path(args.flag::<cli::surface::Message, _>());
        printed(&g, format_above!(args), |cfg, manifest, out| {
            surface::changes(cfg, manifest, range, check.as_deref(), out)
        })
    }
}
