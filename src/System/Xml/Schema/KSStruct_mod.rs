use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Xml+Schema+KSStruct")]
cordl_type! {
    #[il2cpp("System.Xml.Schema", "KSStruct", feature = "System+Xml+Schema+KSStruct")]
    class KSStruct: __il::Il2CppObject {
        fields {
            pub depth: i32,
            pub ks: __il::Gc<crate::System::Xml::Schema::KeySequence>,
            pub fields: __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Xml::Schema::LocatedActiveAxis>>>,
        }
        methods {
            ctor fn New(ks: __il::Gc<crate::System::Xml::Schema::KeySequence>, dim: i32);
            inst fn _ctor(ks: __il::Gc<crate::System::Xml::Schema::KeySequence>, dim: i32) = ".ctor";
        }
    }
}
