use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Oculus+Platform+Media")]
cordl_type! {
    #[il2cpp("Oculus.Platform", "Media", feature = "Oculus+Platform+Media")]
    class Media: __il::Il2CppObject {
        methods {
            static fn ShareToFacebook(postTextSuggestion: __il::Gc<__il::Il2CppString>, filePath: __il::Gc<__il::Il2CppString>, contentType: crate::Oculus::Platform::MediaContentType) -> __il::Gc<crate::Oculus::Platform::Request_1<__il::Gc<crate::Oculus::Platform::Models::ShareMediaResult>>>;
        }
    }
}
