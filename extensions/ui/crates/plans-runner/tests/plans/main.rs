// One test binary for the plans runner, so the fixtures compile once: each
// part's tests live in their own file under plans/.
#![cfg(test)]

mod count;
mod decisions;
mod files;
mod machine;
mod runner;
mod services;
mod skills;
mod store;
mod support;
mod tools;
mod verify;
