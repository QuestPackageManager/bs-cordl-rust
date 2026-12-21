use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Oculus+Platform+Models+ChallengeEntryList")]
cordl_type! {
    #[il2cpp("Oculus.Platform.Models", "ChallengeEntryList", feature = "Oculus+Platform+Models+ChallengeEntryList")]
    class ChallengeEntryList: crate::Oculus::Platform::Models::DeserializableList_1<__il::Gc<crate::Oculus::Platform::Models::ChallengeEntry>> {
        fields {
            pub TotalCount: u64,
        }
        methods {
            ctor fn New(a: crate::System::IntPtr);
            inst fn _ctor(a: crate::System::IntPtr) = ".ctor";
        }
    }
}
