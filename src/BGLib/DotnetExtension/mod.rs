// namespace Collections;
#[cfg(feature = "ns_BGLib+DotnetExtension+Collections")]
pub mod Collections;
// namespace CommandLine;
#[cfg(feature = "ns_BGLib+DotnetExtension+CommandLine")]
pub mod CommandLine;
// class DateTimeExtensions_mod; export all
#[cfg(feature = "ns_BGLib+DotnetExtension+DateTimeExtensions")]
mod DateTimeExtensions_mod;
#[cfg(feature = "ns_BGLib+DotnetExtension+DateTimeExtensions")]
pub use DateTimeExtensions_mod::*;
// namespace Disposables;
#[cfg(feature = "ns_BGLib+DotnetExtension+Disposables")]
pub mod Disposables;
// class EnvironmentVariableHelper_mod; export all
#[cfg(feature = "ns_BGLib+DotnetExtension+EnvironmentVariableHelper")]
mod EnvironmentVariableHelper_mod;
#[cfg(feature = "ns_BGLib+DotnetExtension+EnvironmentVariableHelper")]
pub use EnvironmentVariableHelper_mod::*;
// class ExternalProcessHelper_mod; export all
#[cfg(feature = "ns_BGLib+DotnetExtension+ExternalProcessHelper")]
mod ExternalProcessHelper_mod;
#[cfg(feature = "ns_BGLib+DotnetExtension+ExternalProcessHelper")]
pub use ExternalProcessHelper_mod::*;
// class IntegerExtensions_mod; export all
#[cfg(feature = "ns_BGLib+DotnetExtension+IntegerExtensions")]
mod IntegerExtensions_mod;
#[cfg(feature = "ns_BGLib+DotnetExtension+IntegerExtensions")]
pub use IntegerExtensions_mod::*;
