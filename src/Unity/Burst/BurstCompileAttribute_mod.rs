use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Unity+Burst+BurstCompileAttribute")]
cordl_type! {
    #[il2cpp("Unity.Burst", "BurstCompileAttribute", feature = "Unity+Burst+BurstCompileAttribute")]
    class BurstCompileAttribute: crate::System::Attribute {
        fields {
            pub _FloatMode_k__BackingField: crate::Unity::Burst::FloatMode,
            pub _FloatPrecision_k__BackingField: crate::Unity::Burst::FloatPrecision,
            pub _compileSynchronously: crate::System::Nullable_1<bool>,
            pub _debug: crate::System::Nullable_1<bool>,
            pub _disableSafetyChecks: crate::System::Nullable_1<bool>,
            pub _disableDirectCall: crate::System::Nullable_1<bool>,
            pub _OptimizeFor_k__BackingField: crate::Unity::Burst::OptimizeFor,
            pub _Options_k__BackingField: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>,
        }
        methods {
            ctor fn New_0();
            ctor fn New_FloatPrecision_FloatMode1(floatPrecision: crate::Unity::Burst::FloatPrecision, floatMode: crate::Unity::Burst::FloatMode);
            ctor fn New_Il2CppArray2(options: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>);
            inst fn _ctor_0() = ".ctor";
            inst fn _ctor_FloatPrecision_FloatMode1(floatPrecision: crate::Unity::Burst::FloatPrecision, floatMode: crate::Unity::Burst::FloatMode) = ".ctor";
            inst fn _ctor_Il2CppArray2(options: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>) = ".ctor";
            inst fn get_CompileSynchronously() -> bool;
            inst fn get_Debug() -> bool;
            inst fn get_DisableDirectCall() -> bool;
            inst fn get_DisableSafetyChecks() -> bool;
            inst fn get_FloatMode() -> crate::Unity::Burst::FloatMode;
            inst fn get_FloatPrecision() -> crate::Unity::Burst::FloatPrecision;
            inst fn get_OptimizeFor() -> crate::Unity::Burst::OptimizeFor;
            inst fn get_Options() -> __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>;
            inst fn set_CompileSynchronously(value: bool);
            inst fn set_Debug(value: bool);
            inst fn set_DisableDirectCall(value: bool);
            inst fn set_DisableSafetyChecks(value: bool);
            inst fn set_FloatMode(value: crate::Unity::Burst::FloatMode);
            inst fn set_FloatPrecision(value: crate::Unity::Burst::FloatPrecision);
            inst fn set_OptimizeFor(value: crate::Unity::Burst::OptimizeFor);
            inst fn set_Options(value: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>);
        }
    }
}
