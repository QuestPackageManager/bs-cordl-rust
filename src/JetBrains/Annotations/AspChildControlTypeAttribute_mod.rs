use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_JetBrains+Annotations+AspChildControlTypeAttribute")]
cordl_type! {
    #[il2cpp("JetBrains.Annotations", "AspChildControlTypeAttribute", feature = "JetBrains+Annotations+AspChildControlTypeAttribute")]
    class AspChildControlTypeAttribute: crate::System::Attribute {
        fields {
            pub _TagName_k__BackingField: __il::Gc<__il::Il2CppString>,
            pub _ControlType_k__BackingField: __il::Gc<crate::System::Type>,
        }
        methods {
            ctor fn New(tagName: __il::Gc<__il::Il2CppString>, controlType: __il::Gc<crate::System::Type>);
            inst fn _ctor(tagName: __il::Gc<__il::Il2CppString>, controlType: __il::Gc<crate::System::Type>) = ".ctor";
            inst fn get_ControlType() -> __il::Gc<crate::System::Type>;
            inst fn get_TagName() -> __il::Gc<__il::Il2CppString>;
            inst fn set_ControlType(value: __il::Gc<crate::System::Type>);
            inst fn set_TagName(value: __il::Gc<__il::Il2CppString>);
        }
    }
}
