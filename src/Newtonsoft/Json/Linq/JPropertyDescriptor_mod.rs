use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Newtonsoft+Json+Linq+JPropertyDescriptor")]
cordl_type! {
    #[il2cpp("Newtonsoft.Json.Linq", "JPropertyDescriptor", feature = "Newtonsoft+Json+Linq+JPropertyDescriptor")]
    class JPropertyDescriptor: crate::System::ComponentModel::PropertyDescriptor {
        methods {
            virtual(17) fn CanResetValue(component: __il::Gc<__il::Il2CppObject>) -> bool;
            static fn CastInstance(instance: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::Newtonsoft::Json::Linq::JObject>;
            virtual(18) fn GetValue(component: __il::Gc<__il::Il2CppObject>) -> __il::Gc<__il::Il2CppObject>;
            ctor fn New(name: __il::Gc<__il::Il2CppString>);
            virtual(20) fn ResetValue(component: __il::Gc<__il::Il2CppObject>);
            virtual(21) fn SetValue(component: __il::Gc<__il::Il2CppObject>, value: __il::Gc<__il::Il2CppObject>);
            virtual(22) fn ShouldSerializeValue(component: __il::Gc<__il::Il2CppObject>) -> bool;
            inst fn _ctor(name: __il::Gc<__il::Il2CppString>) = ".ctor";
            virtual(13) fn get_ComponentType() -> __il::Gc<crate::System::Type>;
            virtual(15) fn get_IsReadOnly() -> bool;
            virtual(8) fn get_NameHashCode() -> i32;
            virtual(16) fn get_PropertyType() -> __il::Gc<crate::System::Type>;
        }
    }
}
