use crate::__cordl::prelude::*;
// The parent, `crate::GlobalNamespace::ObservableVariable_1<T>`,
// stores a type parameter, so where it ends is different for each type.
// IL2CPP puts the fields of this class right after that. `parent_fields`
// repeats the ones of the parent for Rust to find the same offsets.
#[cfg(feature = "cordl_class_Cvar_1")]
cordl_type! {
    #[il2cpp("", "Cvar`1", feature = "Cvar_1")]
    class Cvar_1<T>: crate::GlobalNamespace::ObservableVariable_1<T>, parent_fields = 0x10 {
        __cordl_parent_didChangeEvent: __il::Gc<crate::System::Action>,
        __cordl_parent__value: T,
    }, contract = Cvar_1_Methods {
        fields {
            pub _initialValue: T,
        }
        methods {
            static fn EnsureAllCvarsRegistered();
            ctor fn New(name: __il::Gc<__il::Il2CppString>, initialValue: T);
            static fn Reset();
            static fn TryGetValue(name: __il::Gc<__il::Il2CppString>, value: __il::ByRefMut<T>) -> bool;
            static fn TrySetValue(name: __il::Gc<__il::Il2CppString>, value: T) -> bool;
            inst fn _ctor(name: __il::Gc<__il::Il2CppString>, initialValue: T) = ".ctor";
            static fn get_All() -> __il::Gc<crate::System::Collections::Generic::IReadOnlyDictionary_2<__il::Gc<__il::Il2CppString>, __il::Gc<crate::GlobalNamespace::Cvar_1<T>>>>;
            inst fn get_initialValue() -> T;
        }
    }
}
