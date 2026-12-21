use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_NullAllowedIfAttribute")]
cordl_type! {
    #[il2cpp("", "NullAllowedIfAttribute", feature = "NullAllowedIfAttribute")]
    class NullAllowedIfAttribute: crate::GlobalNamespace::NullAllowedAttribute {
        fields {
            pub propertyName: __il::Gc<__il::Il2CppString>,
            pub _valueToCompare: __il::Gc<__il::Il2CppObject>,
            pub _comparisonOperation: crate::GlobalNamespace::ComparisonOperation,
        }
        methods {
            inst fn IsNullAllowedForValue(value: __il::Gc<__il::Il2CppObject>, context: crate::GlobalNamespace::NullAllowedContext) -> bool;
            ctor fn New_ComparisonOperation_Il2CppObject_NullAllowedContext1(propertyName: __il::Gc<__il::Il2CppString>, comparisonOperation: crate::GlobalNamespace::ComparisonOperation, valueToCompare: __il::Gc<__il::Il2CppObject>, context: crate::GlobalNamespace::NullAllowedContext);
            ctor fn New_Il2CppObject_NullAllowedContext0(propertyName: __il::Gc<__il::Il2CppString>, equalsTo: __il::Gc<__il::Il2CppObject>, context: crate::GlobalNamespace::NullAllowedContext);
            inst fn _ctor_ComparisonOperation_Il2CppObject_NullAllowedContext1(propertyName: __il::Gc<__il::Il2CppString>, comparisonOperation: crate::GlobalNamespace::ComparisonOperation, valueToCompare: __il::Gc<__il::Il2CppObject>, context: crate::GlobalNamespace::NullAllowedContext) = ".ctor";
            inst fn _ctor_Il2CppObject_NullAllowedContext0(propertyName: __il::Gc<__il::Il2CppString>, equalsTo: __il::Gc<__il::Il2CppObject>, context: crate::GlobalNamespace::NullAllowedContext) = ".ctor";
        }
    }
}
