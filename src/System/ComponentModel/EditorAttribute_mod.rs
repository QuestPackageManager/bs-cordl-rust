use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+ComponentModel+EditorAttribute")]
cordl_type! {
    #[il2cpp("System.ComponentModel", "EditorAttribute", feature = "System+ComponentModel+EditorAttribute")]
    class EditorAttribute: crate::System::Attribute {
        fields {
            pub _typeId: __il::Gc<__il::Il2CppString>,
            pub _EditorBaseTypeName_k__BackingField: __il::Gc<__il::Il2CppString>,
            pub _EditorTypeName_k__BackingField: __il::Gc<__il::Il2CppString>,
        }
        methods {
            virtual(0) fn Equals(obj: __il::Gc<__il::Il2CppObject>) -> bool;
            virtual(2) fn GetHashCode() -> i32;
            ctor fn New(typeName: __il::Gc<__il::Il2CppString>, baseTypeName: __il::Gc<__il::Il2CppString>);
            inst fn _ctor(typeName: __il::Gc<__il::Il2CppString>, baseTypeName: __il::Gc<__il::Il2CppString>) = ".ctor";
            inst fn get_EditorBaseTypeName() -> __il::Gc<__il::Il2CppString>;
            inst fn get_EditorTypeName() -> __il::Gc<__il::Il2CppString>;
            virtual(4) fn get_TypeId() -> __il::Gc<__il::Il2CppObject>;
        }
    }
}
