use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Linq+Expressions+LabelTarget")]
cordl_type! {
    #[il2cpp("System.Linq.Expressions", "LabelTarget", feature = "System+Linq+Expressions+LabelTarget")]
    class LabelTarget: __il::Il2CppObject {
        fields {
            pub _Name_k__BackingField: __il::Gc<__il::Il2CppString>,
            pub _Type_k__BackingField: __il::Gc<crate::System::Type>,
        }
        methods {
            ctor fn New(_cordl_type: __il::Gc<crate::System::Type>, name: __il::Gc<__il::Il2CppString>);
            virtual(3) fn ToString() -> __il::Gc<__il::Il2CppString>;
            inst fn _ctor(_cordl_type: __il::Gc<crate::System::Type>, name: __il::Gc<__il::Il2CppString>) = ".ctor";
            inst fn get_Name() -> __il::Gc<__il::Il2CppString>;
            inst fn get_Type() -> __il::Gc<crate::System::Type>;
        }
    }
}
