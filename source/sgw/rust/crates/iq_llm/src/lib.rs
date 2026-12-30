// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
pub mod brief;
pub mod client;
pub mod config;
pub mod json;
pub mod online;
pub mod purpose;
pub mod pictures;
pub mod queue;
pub mod transcript;
pub mod warm;

pub use client::{strip_think, Client, LlmError, Message, Request, Result, Status};
pub use config::{Backend, Config};
pub use pictures::{PictureReading, PictureRequest, PictureSetting};
pub use queue::{Queue, Task, Ticket};
pub use warm::KeepWarm;
pub use transcript::{estimate_tokens, AnalysisRequest, Event, Question, Transcript};

pub const CHARS_PER_TOKEN: f64 = 3.5;

impl Client {
    pub fn analyze(&self, req: &AnalysisRequest) -> Result<serde_json::Value> {
        self.ask_json(&req.to_request(self.config()))
    }
}
