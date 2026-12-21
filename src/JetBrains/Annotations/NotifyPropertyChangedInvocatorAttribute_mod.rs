use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_JetBrains+Annotations+NotifyPropertyChangedInvocatorAttribute")]
cordl_type! {
    #[il2cpp("JetBrains.Annotations", "NotifyPropertyChangedInvocatorAttribute", feature = "JetBrains+Annotations+NotifyPropertyChangedInvocatorAttribute")]
    class NotifyPropertyChangedInvocatorAttribute: crate::System::Attribute {
        fields {
            pub _ParameterName_k__BackingField: __il::Gc<__il::Il2CppString>,
        }
        methods {
            ctor fn New_0();
            ctor fn New_Il2CppString1(parameterName: __il::Gc<__il::Il2CppString>);
            inst fn _ctor_0() = ".ctor";
            inst fn _ctor_Il2CppString1(parameterName: __il::Gc<__il::Il2CppString>) = ".ctor";
            inst fn get_ParameterName() -> __il::Gc<__il::Il2CppString>;
            inst fn set_ParameterName(value: __il::Gc<__il::Il2CppString>);
        }
    }
}
