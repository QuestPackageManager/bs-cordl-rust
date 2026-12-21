use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Oculus+Platform+Models+ChallengeList")]
cordl_type! {
    #[il2cpp("Oculus.Platform.Models", "ChallengeList", feature = "Oculus+Platform+Models+ChallengeList")]
    class ChallengeList: crate::Oculus::Platform::Models::DeserializableList_1<__il::Gc<crate::Oculus::Platform::Models::Challenge>> {
        fields {
            pub TotalCount: u64,
        }
        methods {
            ctor fn New(a: crate::System::IntPtr);
            inst fn _ctor(a: crate::System::IntPtr) = ".ctor";
        }
    }
}
