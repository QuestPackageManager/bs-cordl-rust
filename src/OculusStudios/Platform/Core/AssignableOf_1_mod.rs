use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_OculusStudios+Platform+Core+AssignableOf_1")]
cordl_type! {
    #[il2cpp("OculusStudios.Platform.Core", "AssignableOf`1", feature = "OculusStudios+Platform+Core+AssignableOf_1")]
    class AssignableOf_1<TBase>: __il::Il2CppObject {
        fields {
            pub _cordl_type: __il::Gc<crate::System::Type>,
        }
        methods {
            ctor fn New(_cordl_type: __il::Gc<crate::System::Type>);
            virtual(3) fn ToString() -> __il::Gc<__il::Il2CppString>;
            inst fn _ctor(_cordl_type: __il::Gc<crate::System::Type>) = ".ctor";
            inst fn get_name() -> __il::Gc<__il::Il2CppString>;
            static fn op_Implicit_AssignableOf_1_1(wrapper: __il::Gc<crate::OculusStudios::Platform::Core::AssignableOf_1<TBase>>) -> __il::Gc<crate::System::Type> = "op_Implicit";
            static fn op_Implicit_Type0(obj: __il::Gc<crate::System::Type>) -> __il::Gc<crate::OculusStudios::Platform::Core::AssignableOf_1<TBase>> = "op_Implicit";
        }
    }
}
