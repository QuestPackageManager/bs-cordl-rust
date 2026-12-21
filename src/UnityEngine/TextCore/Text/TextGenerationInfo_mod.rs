use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+TextCore+Text+TextGenerationInfo")]
cordl_type! {
    #[il2cpp("UnityEngine.TextCore.Text", "TextGenerationInfo", feature = "UnityEngine+TextCore+Text+TextGenerationInfo")]
    class TextGenerationInfo: __il::Il2CppObject {
        methods {
            static fn Create(isPermanent: bool) -> crate::System::IntPtr;
            static fn Destroy(ptr: crate::System::IntPtr);
            static fn DestroyAllTempAllocations();
            static fn OnRepaintEnd();
            static fn get_CurrentGenerationIteration() -> i32;
            static fn set_CurrentGenerationIteration(value: i32);
        }
    }
}
