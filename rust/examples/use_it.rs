// Copyright (c) 2016 Tony Kuzub, contributor and maintainer (i@like.audio). Licensed under the Apache License, Version 2.0 (http://www.apache.org/licenses/LICENSE-2.0). Ward-Beck Systems is a trademark (Ward-Beck.com - Ward-Beck.ca).
// A tone 10 decibels under THRESHOLD leaves 20 decibels under it.
use wbs_expander::M467E;
use serde_json::json;

fn main() {
    let mut expander = M467E::new();
    expander.set(json!({"thld_db": -40.0, "ratio": 2.0}).as_object().unwrap()).expect("a setting in its range");
    let mut left: Vec<f32> = (0..48000).map(|sample_index| 0.00316228 * (sample_index as f32 * 0.1309).sin()).collect();
    let mut right = left.clone();
    for (left_block, right_block) in left.chunks_mut(256).zip(right.chunks_mut(256)) {
        expander.process(48000, &mut [left_block, right_block]); // planar blocks, changed in place
    }
    println!("{}", expander.meters());
}
