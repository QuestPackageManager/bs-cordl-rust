use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Unity+Properties+TypeTraits_1")]
cordl_type! {
    #[il2cpp("Unity.Properties", "TypeTraits`1", feature = "Unity+Properties+TypeTraits_1")]
    class TypeTraits_1<T>: __il::Il2CppObject {
        methods {
            static fn get_CanBeNull() -> bool;
            static fn get_IsAbstract() -> bool;
            static fn get_IsAbstractOrInterface() -> bool;
            static fn get_IsArray() -> bool;
            static fn get_IsContainer() -> bool;
            static fn get_IsEnum() -> bool;
            static fn get_IsInterface() -> bool;
            static fn get_IsNullable() -> bool;
            static fn get_IsObject() -> bool;
            static fn get_IsPrimitive() -> bool;
            static fn get_IsString() -> bool;
            static fn get_IsUnityObject() -> bool;
            static fn get_IsValueType() -> bool;
        }
    }
}
