use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Oculus+Platform+UserAgeCategory")]
cordl_type! {
    #[il2cpp("Oculus.Platform", "UserAgeCategory", feature = "Oculus+Platform+UserAgeCategory")]
    class UserAgeCategory: __il::Il2CppObject {
        methods {
            static fn Get() -> __il::Gc<crate::Oculus::Platform::Request_1<__il::Gc<crate::Oculus::Platform::Models::UserAccountAgeCategory>>>;
            static fn Report(age_category: crate::Oculus::Platform::AppAgeCategory) -> __il::Gc<crate::Oculus::Platform::Request>;
        }
    }
}
