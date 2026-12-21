use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_NullAllowedIf")]
cordl_type! {
    #[il2cpp("", "NullAllowedIf", feature = "NullAllowedIf")]
    class NullAllowedIf: crate::GlobalNamespace::NullAllowed {
        fields {
            pub propertyName: __il::Gc<__il::Il2CppString>,
            pub _valueToCompare: __il::Gc<__il::Il2CppObject>,
            pub _comparisonOperation: crate::GlobalNamespace::ComparisonOperation,
        }
        methods {
            inst fn IsNullAllowedFor(value: __il::Gc<__il::Il2CppObject>, context: crate::GlobalNamespace::NullAllowed_Context) -> bool;
            ctor fn New_ComparisonOperation_Il2CppObject_NullAllowed_Context1(propertyName: __il::Gc<__il::Il2CppString>, comparisonOperation: crate::GlobalNamespace::ComparisonOperation, valueToCompare: __il::Gc<__il::Il2CppObject>, context: crate::GlobalNamespace::NullAllowed_Context);
            ctor fn New_Il2CppObject_NullAllowed_Context0(propertyName: __il::Gc<__il::Il2CppString>, equalsTo: __il::Gc<__il::Il2CppObject>, context: crate::GlobalNamespace::NullAllowed_Context);
            inst fn _ctor_ComparisonOperation_Il2CppObject_NullAllowed_Context1(propertyName: __il::Gc<__il::Il2CppString>, comparisonOperation: crate::GlobalNamespace::ComparisonOperation, valueToCompare: __il::Gc<__il::Il2CppObject>, context: crate::GlobalNamespace::NullAllowed_Context) = ".ctor";
            inst fn _ctor_Il2CppObject_NullAllowed_Context0(propertyName: __il::Gc<__il::Il2CppString>, equalsTo: __il::Gc<__il::Il2CppObject>, context: crate::GlobalNamespace::NullAllowed_Context) = ".ctor";
        }
    }
}
