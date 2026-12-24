use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Dynamic+ConvertBinder")]
cordl_type! {
    #[il2cpp("System.Dynamic", "ConvertBinder", feature = "System+Dynamic+ConvertBinder")]
    class ConvertBinder: crate::System::Dynamic::DynamicMetaObjectBinder, contract = ConvertBinder_Methods {
        fields {
            pub _Type_k__BackingField: __il::Gc<crate::System::Type>,
        }
        methods {
            inst fn Bind(target: __il::Gc<crate::System::Dynamic::DynamicMetaObject>, args: __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Dynamic::DynamicMetaObject>>>) -> __il::Gc<crate::System::Dynamic::DynamicMetaObject>;
            inst fn FallbackConvert_DynamicMetaObject0(target: __il::Gc<crate::System::Dynamic::DynamicMetaObject>) -> __il::Gc<crate::System::Dynamic::DynamicMetaObject> = "FallbackConvert";
            abstract(9) fn FallbackConvert_DynamicMetaObject1(target: __il::Gc<crate::System::Dynamic::DynamicMetaObject>, errorSuggestion: __il::Gc<crate::System::Dynamic::DynamicMetaObject>) -> __il::Gc<crate::System::Dynamic::DynamicMetaObject> = "FallbackConvert";
            inst fn get_Type() -> __il::Gc<crate::System::Type>;
        }
    }
}
