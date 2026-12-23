// SPDX-License-Identifier: GPL-2.0-or-later
//! Dry-console measurements. Keep the rotary cabinet and scanner out of the chain.
mod loading;
mod percussion;
mod preamp;

use std::{error::Error, fs, path::Path};

const RATE: usize = 48_000;

pub fn report(destination: &Path) -> Result<(), Box<dyn Error>> {
    fs::create_dir_all(destination)?;
    let (levels, pedal) = preamp::reports();
    fs::write(destination.join("preamp-levels.csv"), levels)?;
    fs::write(destination.join("swell.csv"), pedal)?;
    fs::write(destination.join("shared-load.csv"), loading::report()?)?;
    fs::write(destination.join("recharge.csv"), percussion::report()?)?;
    println!("RF_ORGAN_LAB_DRY_CONSOLE path={}", destination.display());
    Ok(())
}
