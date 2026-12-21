use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Mono+Security+Interface+ValidationResult")]
cordl_type! {
    #[il2cpp("Mono.Security.Interface", "ValidationResult", feature = "Mono+Security+Interface+ValidationResult")]
    class ValidationResult: __il::Il2CppObject {
        fields {
            pub trusted: bool,
            pub user_denied: bool,
            pub error_code: i32,
            pub policy_errors: crate::System::Nullable_1<crate::Mono::Security::Interface::MonoSslPolicyErrors>,
        }
        methods {
            ctor fn New(trusted: bool, user_denied: bool, error_code: i32, policy_errors: crate::System::Nullable_1<crate::Mono::Security::Interface::MonoSslPolicyErrors>);
            inst fn _ctor(trusted: bool, user_denied: bool, error_code: i32, policy_errors: crate::System::Nullable_1<crate::Mono::Security::Interface::MonoSslPolicyErrors>) = ".ctor";
            inst fn get_Trusted() -> bool;
            inst fn get_UserDenied() -> bool;
        }
    }
}
