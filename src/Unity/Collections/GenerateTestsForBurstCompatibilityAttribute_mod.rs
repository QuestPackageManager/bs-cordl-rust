use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Unity+Collections+GenerateTestsForBurstCompatibilityAttribute")]
cordl_type! {
    #[il2cpp("Unity.Collections", "GenerateTestsForBurstCompatibilityAttribute", feature = "Unity+Collections+GenerateTestsForBurstCompatibilityAttribute")]
    class GenerateTestsForBurstCompatibilityAttribute: crate::System::Attribute {
        fields {
            pub _GenericTypeArguments_k__BackingField: __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Type>>>,
            pub RequiredUnityDefine: __il::Gc<__il::Il2CppString>,
            pub CompileTarget: crate::Unity::Collections::GenerateTestsForBurstCompatibilityAttribute_BurstCompatibleCompileTarget,
        }
        types {
            #[cfg(feature = "Unity+Collections+GenerateTestsForBurstCompatibilityAttribute+BurstCompatibleCompileTarget")]
            pub BurstCompatibleCompileTarget = crate::Unity::Collections::GenerateTestsForBurstCompatibilityAttribute_BurstCompatibleCompileTarget;
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
            inst fn get_GenericTypeArguments() -> __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Type>>>;
            inst fn set_GenericTypeArguments(value: __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Type>>>);
        }
    }
}
#[cfg(
    feature = "cordl_class_Unity+Collections+GenerateTestsForBurstCompatibilityAttribute+BurstCompatibleCompileTarget"
)]
cordl_type! {
    #[il2cpp("Unity.Collections", "GenerateTestsForBurstCompatibilityAttribute/BurstCompatibleCompileTarget")]
    enum GenerateTestsForBurstCompatibilityAttribute_BurstCompatibleCompileTarget: i32 {
        Editor = 1i32,
        Player = 0i32,
        PlayerAndEditor = 2i32,
    }
}
