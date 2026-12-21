use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_ConstructorStringExtensions")]
cordl_type! {
    #[il2cpp("", "ConstructorStringExtensions", feature = "ConstructorStringExtensions")]
    class ConstructorStringExtensions: __il::Il2CppObject {
        methods {
            static fn ToConstructorString_List_1_3<T>(list: __il::Gc<crate::System::Collections::Generic::List_1<T>>) -> __il::Gc<__il::Il2CppString> = "ToConstructorString";
            static fn ToConstructorString_Pose2(pose: crate::UnityEngine::Pose) -> __il::Gc<__il::Il2CppString> = "ToConstructorString";
            static fn ToConstructorString_Quaternion1(quaternion: crate::UnityEngine::Quaternion) -> __il::Gc<__il::Il2CppString> = "ToConstructorString";
            static fn ToConstructorString_Vector3_0(vector: crate::UnityEngine::Vector3) -> __il::Gc<__il::Il2CppString> = "ToConstructorString";
        }
    }
}
