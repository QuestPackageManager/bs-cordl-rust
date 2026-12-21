use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Runtime+CompilerServices+StrongBox_1")]
cordl_type! {
    #[il2cpp("System.Runtime.CompilerServices", "StrongBox`1", feature = "System+Runtime+CompilerServices+StrongBox_1")]
    class StrongBox_1<T>: __il::Il2CppObject {
        implements {
            crate::System::Runtime::CompilerServices::IStrongBox,
        }
        fields {
            pub Value: T,
        }
        methods {
            ctor fn New_0();
            ctor fn New_T1(value: T);
            inst fn System_Runtime_CompilerServices_IStrongBox_get_Value() -> __il::Gc<__il::Il2CppObject> = "System.Runtime.CompilerServices.IStrongBox.get_Value";
            inst fn System_Runtime_CompilerServices_IStrongBox_set_Value(value: __il::Gc<__il::Il2CppObject>) = "System.Runtime.CompilerServices.IStrongBox.set_Value";
            inst fn _ctor_0() = ".ctor";
            inst fn _ctor_T1(value: T) = ".ctor";
        }
    }
}
