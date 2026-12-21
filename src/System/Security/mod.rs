// namespace AccessControl;
#[cfg(feature = "ns_System+Security+AccessControl")]
pub mod AccessControl;
// namespace Authentication;
#[cfg(feature = "ns_System+Security+Authentication")]
pub mod Authentication;
// namespace Claims;
#[cfg(feature = "ns_System+Security+Claims")]
pub mod Claims;
// class CodeAccessPermission_mod; export all
#[cfg(feature = "ns_System+Security+CodeAccessPermission")]
mod CodeAccessPermission_mod;
#[cfg(feature = "ns_System+Security+CodeAccessPermission")]
pub use CodeAccessPermission_mod::*;
// namespace Cryptography;
#[cfg(feature = "ns_System+Security+Cryptography")]
pub mod Cryptography;
// class IPermission_mod; export all
#[cfg(feature = "ns_System+Security+IPermission")]
mod IPermission_mod;
#[cfg(feature = "ns_System+Security+IPermission")]
pub use IPermission_mod::*;
// class ISecurityEncodable_mod; export all
#[cfg(feature = "ns_System+Security+ISecurityEncodable")]
mod ISecurityEncodable_mod;
#[cfg(feature = "ns_System+Security+ISecurityEncodable")]
pub use ISecurityEncodable_mod::*;
// class NamedPermissionSet_mod; export all
#[cfg(feature = "ns_System+Security+NamedPermissionSet")]
mod NamedPermissionSet_mod;
#[cfg(feature = "ns_System+Security+NamedPermissionSet")]
pub use NamedPermissionSet_mod::*;
// class PermissionSet_mod; export all
#[cfg(feature = "ns_System+Security+PermissionSet")]
mod PermissionSet_mod;
#[cfg(feature = "ns_System+Security+PermissionSet")]
pub use PermissionSet_mod::*;
// namespace Permissions;
#[cfg(feature = "ns_System+Security+Permissions")]
pub mod Permissions;
// namespace Policy;
#[cfg(feature = "ns_System+Security+Policy")]
pub mod Policy;
// namespace Principal;
#[cfg(feature = "ns_System+Security+Principal")]
pub mod Principal;
// class SecureString_mod; export all
#[cfg(feature = "ns_System+Security+SecureString")]
mod SecureString_mod;
#[cfg(feature = "ns_System+Security+SecureString")]
pub use SecureString_mod::*;
// class SecurityDocument_mod; export all
#[cfg(feature = "ns_System+Security+SecurityDocument")]
mod SecurityDocument_mod;
#[cfg(feature = "ns_System+Security+SecurityDocument")]
pub use SecurityDocument_mod::*;
// class SecurityElementType_mod; export all
#[cfg(feature = "ns_System+Security+SecurityElementType")]
mod SecurityElementType_mod;
#[cfg(feature = "ns_System+Security+SecurityElementType")]
pub use SecurityElementType_mod::*;
// class SecurityElement_mod; export all
#[cfg(feature = "ns_System+Security+SecurityElement")]
mod SecurityElement_mod;
#[cfg(feature = "ns_System+Security+SecurityElement")]
pub use SecurityElement_mod::*;
// class SecurityException_mod; export all
#[cfg(feature = "ns_System+Security+SecurityException")]
mod SecurityException_mod;
#[cfg(feature = "ns_System+Security+SecurityException")]
pub use SecurityException_mod::*;
// class SecurityManager_mod; export all
#[cfg(feature = "ns_System+Security+SecurityManager")]
mod SecurityManager_mod;
#[cfg(feature = "ns_System+Security+SecurityManager")]
pub use SecurityManager_mod::*;
// class SecurityTreatAsSafeAttribute_mod; export all
#[cfg(feature = "ns_System+Security+SecurityTreatAsSafeAttribute")]
mod SecurityTreatAsSafeAttribute_mod;
#[cfg(feature = "ns_System+Security+SecurityTreatAsSafeAttribute")]
pub use SecurityTreatAsSafeAttribute_mod::*;
// namespace Util;
#[cfg(feature = "ns_System+Security+Util")]
pub mod Util;
// class XmlSyntaxException_mod; export all
#[cfg(feature = "ns_System+Security+XmlSyntaxException")]
mod XmlSyntaxException_mod;
#[cfg(feature = "ns_System+Security+XmlSyntaxException")]
pub use XmlSyntaxException_mod::*;
