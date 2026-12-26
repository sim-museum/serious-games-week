// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use crate::client::{Client, LlmError, Message, Request, Result};
use crate::transcript::AnalysisRequest;
use serde_json::Value;
use std::sync::mpsc::{channel, Sender};
use std::sync::{Arc, Condvar, Mutex};
use std::thread::JoinHandle;

pub enum Task {
    Chat(Vec<Message>),
    Json(Request),
    Analysis(AnalysisRequest),
}
impl From<Vec<Message>> for Task {
    fn from(m: Vec<Message>) -> Self {
        Task::Chat(m)
    }
}
impl From<Request> for Task {
    fn from(r: Request) -> Self {
        Task::Json(r)
    }
}
impl From<AnalysisRequest> for Task {
    fn from(r: AnalysisRequest) -> Self {
        Task::Analysis(r)
    }
}

type Slot = Arc<(Mutex<Option<Result<Value>>>, Condvar)>;

#[derive(Clone)]
pub struct Ticket {
    slot: Slot,
}

impl Ticket {
    pub fn ready(r: Result<Value>) -> Ticket {
        let t = Ticket { slot: Arc::new((Mutex::new(None), Condvar::new())) };
        t.fill(r);
        t
    }
    fn fill(&self, r: Result<Value>) {
        let (m, cv) = &*self.slot;
        let mut g = m.lock().unwrap();
        if g.is_none() {
            *g = Some(r);
            cv.notify_all();
        }
    }
    pub fn try_result(&self) -> Option<Result<Value>> {
        self.slot.0.lock().unwrap().clone()
    }
    pub fn wait(&self) -> Result<Value> {
        let (m, cv) = &*self.slot;
        let mut g = m.lock().unwrap();
        loop {
            if let Some(r) = g.clone() {
                return r;
            }
            g = cv.wait(g).unwrap();
        }
    }
    pub fn cancel(&self) {
        self.fill(Err(LlmError::Cancelled));
    }
    pub fn is_done(&self) -> bool {
        self.slot.0.lock().unwrap().is_some()
    }
}

pub struct Queue {
    tx: Option<Sender<(Task, Ticket)>>,
    worker: Option<JoinHandle<()>>,
}

impl Queue {
    pub fn new(client: Client) -> Queue {
        let (tx, rx) = channel::<(Task, Ticket)>();
        let worker = std::thread::spawn(move || {
            while let Ok((task, ticket)) = rx.recv() {
                if ticket.is_done() {
                    continue;
                }
                let r = match task {
                    Task::Chat(m) => client.chat(&m).map(Value::String),
                    Task::Json(r) => client.ask_json(&r),
                    Task::Analysis(a) => client.ask_json(&a.to_request(client.config())),
                };
                ticket.fill(r);
            }
        });
        Queue { tx: Some(tx), worker: Some(worker) }
    }

    pub fn submit(&self, task: impl Into<Task>) -> Ticket {
        let ticket = Ticket { slot: Arc::new((Mutex::new(None), Condvar::new())) };
        let sent = self.tx.as_ref().map(|tx| tx.send((task.into(), ticket.clone())).is_ok());
        if sent != Some(true) {
            ticket.fill(Err(LlmError::Cancelled));
        }
        ticket
    }
}

impl Drop for Queue {
    fn drop(&mut self) {
        self.tx.take();
        self.worker.take();
    }
}
