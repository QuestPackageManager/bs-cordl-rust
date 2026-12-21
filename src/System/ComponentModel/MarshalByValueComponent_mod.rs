use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+ComponentModel+MarshalByValueComponent")]
cordl_type! {
    #[il2cpp("System.ComponentModel", "MarshalByValueComponent", feature = "System+ComponentModel+MarshalByValueComponent")]
    class MarshalByValueComponent: __il::Il2CppObject {
        implements {
            crate::System::ComponentModel::IComponent,
            crate::System::IDisposable,
            crate::System::IServiceProvider,
        }
        fields {
            pub _site: __il::Gc<crate::System::ComponentModel::ISite>,
            pub _events: __il::Gc<crate::System::ComponentModel::EventHandlerList>,
        }
        methods {
            inst fn Dispose_0() = "Dispose";
            virtual(8) fn Dispose__cordl_bool1(disposing: bool) = "Dispose";
            virtual(1) fn Finalize();
            virtual(9) fn GetService(service: __il::Gc<crate::System::Type>) -> __il::Gc<__il::Il2CppObject>;
            ctor fn New();
            virtual(3) fn ToString() -> __il::Gc<__il::Il2CppString>;
            inst fn _ctor() = ".ctor";
            virtual(7) fn get_Site() -> __il::Gc<crate::System::ComponentModel::ISite>;
        }
    }
}
