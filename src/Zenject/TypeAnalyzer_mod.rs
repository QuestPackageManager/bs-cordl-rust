use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Zenject+TypeAnalyzer")]
cordl_type! {
    #[il2cpp("Zenject", "TypeAnalyzer", feature = "Zenject+TypeAnalyzer")]
    class TypeAnalyzer: __il::Il2CppObject {
        consts {
            ReflectionBakingFactoryMethodName: &'static str = "__zenCreate";
            ReflectionBakingFieldSetterPrefix: &'static str = "__zenFieldSetter";
            ReflectionBakingGetInjectInfoMethodName: &'static str = "__zenCreateInjectTypeInfo";
            ReflectionBakingInjectMethodPrefix: &'static str = "__zenInjectMethod";
            ReflectionBakingPropertySetterPrefix: &'static str = "__zenPropertySetter";
        }
        methods {
            static fn CreateTypeInfoFromReflection(_cordl_type: __il::Gc<crate::System::Type>) -> __il::Gc<crate::Zenject::InjectTypeInfo>;
            static fn GetInfoInternal(_cordl_type: __il::Gc<crate::System::Type>) -> __il::Gc<crate::Zenject::InjectTypeInfo>;
            static fn GetInfo_0<T>() -> __il::Gc<crate::Zenject::InjectTypeInfo> = "GetInfo";
            static fn GetInfo_Type1(_cordl_type: __il::Gc<crate::System::Type>) -> __il::Gc<crate::Zenject::InjectTypeInfo> = "GetInfo";
            static fn HasInfo_0<T>() -> bool = "HasInfo";
            static fn HasInfo_Type1(_cordl_type: __il::Gc<crate::System::Type>) -> bool = "HasInfo";
            static fn IsStaticType(_cordl_type: __il::Gc<crate::System::Type>) -> bool;
            static fn NoDomainReloadInit();
            static fn ShouldAllowDuringValidationInternal(_cordl_type: __il::Gc<crate::System::Type>) -> bool;
            static fn ShouldAllowDuringValidation_0<T>() -> bool = "ShouldAllowDuringValidation";
            static fn ShouldAllowDuringValidation_Type1(_cordl_type: __il::Gc<crate::System::Type>) -> bool = "ShouldAllowDuringValidation";
            static fn ShouldSkipTypeAnalysis(_cordl_type: __il::Gc<crate::System::Type>) -> bool;
            static fn TryGetInfo_0<T>() -> __il::Gc<crate::Zenject::InjectTypeInfo> = "TryGetInfo";
            static fn TryGetInfo_Type1(_cordl_type: __il::Gc<crate::System::Type>) -> __il::Gc<crate::Zenject::InjectTypeInfo> = "TryGetInfo";
            static fn get_ReflectionBakingCoverageMode() -> crate::Zenject::ReflectionBakingCoverageModes;
            static fn set_ReflectionBakingCoverageMode(value: crate::Zenject::ReflectionBakingCoverageModes);
        }
    }
}
