use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_JetBrains+Annotations+RazorDirectiveAttribute")]
cordl_type! {
    #[il2cpp("JetBrains.Annotations", "RazorDirectiveAttribute", feature = "JetBrains+Annotations+RazorDirectiveAttribute")]
    class RazorDirectiveAttribute: crate::System::Attribute {
        fields {
            pub _Directive_k__BackingField: __il::Gc<__il::Il2CppString>,
        }
        methods {
            ctor fn New(directive: __il::Gc<__il::Il2CppString>);
            inst fn _ctor(directive: __il::Gc<__il::Il2CppString>) = ".ctor";
            inst fn get_Directive() -> __il::Gc<__il::Il2CppString>;
            inst fn set_Directive(value: __il::Gc<__il::Il2CppString>);
        }
    }
}
