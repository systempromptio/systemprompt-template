//! Tests for `systemprompt_device_members::routines`: the runner over a
//! scripted engine, the run executor over a scripted engine, the fake farm and
//! a scripted remote sessions client, the farm and chats clients over their
//! fakes, and the plans contract.

mod chats_tests;
pub(crate) mod context;
mod desk_tests;
mod execution_remote_tests;
mod execution_tests;
mod fake_chats;
mod farm_credentials;
mod farm_tests;
mod plans_tests;
mod runner_tests;
mod support;

pub(crate) type TestResult = Result<(), Box<dyn std::error::Error>>;
