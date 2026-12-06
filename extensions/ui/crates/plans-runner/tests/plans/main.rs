// One test binary for the plans runner, so the fixtures compile once: each
// part's tests live in their own file under plans/.
#![cfg(test)]

mod contract;
mod count;
mod decisions;
mod files;
mod machine;
mod message;
mod runner;
mod scope;
mod services;
mod skills;
mod store;
mod support;
mod tools;
mod verify;
