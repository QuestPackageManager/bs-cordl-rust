use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+ComponentModel+TypeConverterAttribute")]
cordl_type! {
    #[il2cpp("System.ComponentModel", "TypeConverterAttribute", feature = "System+ComponentModel+TypeConverterAttribute")]
    class TypeConverterAttribute: crate::System::Attribute {
        fields {
            pub _ConverterTypeName_k__BackingField: __il::Gc<__il::Il2CppString>,
        }
        methods {
            virtual(0) fn Equals(obj: __il::Gc<__il::Il2CppObject>) -> bool;
            virtual(2) fn GetHashCode() -> i32;
            ctor fn New_0();
            ctor fn New_Il2CppString2(typeName: __il::Gc<__il::Il2CppString>);
            ctor fn New_Type1(_cordl_type: __il::Gc<crate::System::Type>);
            inst fn _ctor_0() = ".ctor";
            inst fn _ctor_Il2CppString2(typeName: __il::Gc<__il::Il2CppString>) = ".ctor";
            inst fn _ctor_Type1(_cordl_type: __il::Gc<crate::System::Type>) = ".ctor";
            inst fn get_ConverterTypeName() -> __il::Gc<__il::Il2CppString>;
        }
    }
}
