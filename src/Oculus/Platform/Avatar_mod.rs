use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Oculus+Platform+Avatar")]
cordl_type! {
    #[il2cpp("Oculus.Platform", "Avatar", feature = "Oculus+Platform+Avatar")]
    class Avatar: __il::Il2CppObject {
        methods {
            static fn LaunchAvatarEditor(options: __il::Gc<crate::Oculus::Platform::AvatarEditorOptions>) -> __il::Gc<crate::Oculus::Platform::Request_1<__il::Gc<crate::Oculus::Platform::Models::AvatarEditorResult>>>;
        }
    }
}
