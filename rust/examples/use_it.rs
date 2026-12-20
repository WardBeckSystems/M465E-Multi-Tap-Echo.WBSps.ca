// Copyright (c) 2016 Tony Kuzub, contributor and maintainer (i@like.audio). Licensed under the Apache License, Version 2.0 (http://www.apache.org/licenses/LICENSE-2.0). Ward-Beck Systems is a trademark (Ward-Beck.com - Ward-Beck.ca).
//! The M465E Multi-tap Echo in a program of your own: make it, set it, give it a block of audio.

use serde_json::json;

fn main() -> Result<(), String> {
    let mut echo = wbs_multi_tap_echo::M465E::new();
    // tap 1 at 300 milliseconds on the left, more repeats
    echo.set(json!({"tap1_ms": 300.0, "tap1_pan": -1.0, "feedback_pct": 50.0}).as_object().unwrap())?;
    // one block of 256 samples at 48 kilohertz, stereo: one slice for each channel, changed in place
    let (mut left, mut right) = (vec![0.1f32; 256], vec![0.1f32; 256]);
    echo.process(48_000, &mut [&mut left, &mut right]);
    println!("tap 1 plays at {} ms", echo.tap_milliseconds(0));
    println!("meters: {}", echo.meters());
    Ok(())
}
