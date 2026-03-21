use crate::BrewResult;
use crate::delegate;

pub fn run(args: &[String]) -> BrewResult<u8> {
    delegate::run_with_warning(args, "uninstall")
}
