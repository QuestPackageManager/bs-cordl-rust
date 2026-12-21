use crate::__cordl::prelude::*;
// The parent, `crate::GlobalNamespace::RequiredArgument_1<T>`,
// stores a type parameter, so where it ends is different for each type.
// IL2CPP puts the fields of this class right after that. `parent_fields`
// repeats the ones of the parent for Rust to find the same offsets.
#[cfg(feature = "cordl_class_OptionalArgument_1")]
cordl_type! {
    #[il2cpp("", "OptionalArgument`1", feature = "OptionalArgument_1")]
    class OptionalArgument_1<T>: crate::GlobalNamespace::RequiredArgument_1<T>, parent_fields = 0x38 {
        __cordl_parent__value: T,
        __cordl_parent__hasValue: bool,
    } {
        fields {
            pub _defaultValue: T,
        }
        methods {
            inst fn GetValueOrDefault() -> T;
            ctor fn New(name: __il::Gc<__il::Il2CppString>, description: __il::Gc<__il::Il2CppString>, defaultValue: T, autocompleteValues: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>);
            inst fn _ctor(name: __il::Gc<__il::Il2CppString>, description: __il::Gc<__il::Il2CppString>, defaultValue: T, autocompleteValues: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>) = ".ctor";
            virtual(4) fn get_isOptional() -> bool;
        }
    }
}
