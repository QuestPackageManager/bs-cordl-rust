use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Dynamic+SetMemberBinder")]
cordl_type! {
    #[il2cpp("System.Dynamic", "SetMemberBinder", feature = "System+Dynamic+SetMemberBinder")]
    class SetMemberBinder: crate::System::Dynamic::DynamicMetaObjectBinder, contract = SetMemberBinder_Methods {
        fields {
            pub _Name_k__BackingField: __il::Gc<__il::Il2CppString>,
            pub _IgnoreCase_k__BackingField: bool,
        }
        methods {
            inst fn Bind(target: __il::Gc<crate::System::Dynamic::DynamicMetaObject>, args: __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Dynamic::DynamicMetaObject>>>) -> __il::Gc<crate::System::Dynamic::DynamicMetaObject>;
            abstract(9) fn FallbackSetMember_DynamicMetaObject1(target: __il::Gc<crate::System::Dynamic::DynamicMetaObject>, value: __il::Gc<crate::System::Dynamic::DynamicMetaObject>, errorSuggestion: __il::Gc<crate::System::Dynamic::DynamicMetaObject>) -> __il::Gc<crate::System::Dynamic::DynamicMetaObject> = "FallbackSetMember";
            inst fn FallbackSetMember_DynamicMetaObject_DynamicMetaObject0(target: __il::Gc<crate::System::Dynamic::DynamicMetaObject>, value: __il::Gc<crate::System::Dynamic::DynamicMetaObject>) -> __il::Gc<crate::System::Dynamic::DynamicMetaObject> = "FallbackSetMember";
            ctor fn New(name: __il::Gc<__il::Il2CppString>, ignoreCase: bool);
            inst fn _ctor(name: __il::Gc<__il::Il2CppString>, ignoreCase: bool) = ".ctor";
            inst fn get_IgnoreCase() -> bool;
            inst fn get_IsStandardBinder() -> bool;
            inst fn get_Name() -> __il::Gc<__il::Il2CppString>;
            inst fn get_ReturnType() -> __il::Gc<crate::System::Type>;
        }
    }
}
