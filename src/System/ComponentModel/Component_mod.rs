use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+ComponentModel+Component")]
cordl_type! {
    #[il2cpp("System.ComponentModel", "Component", feature = "System+ComponentModel+Component")]
    class Component: crate::System::MarshalByRefObject {
        implements {
            crate::System::ComponentModel::IComponent,
            crate::System::IDisposable,
        }
        fields {
            pub site: __il::Gc<crate::System::ComponentModel::ISite>,
            pub events: __il::Gc<crate::System::ComponentModel::EventHandlerList>,
        }
        methods {
            inst fn Dispose_0() = "Dispose";
            virtual(10) fn Dispose__cordl_bool1(disposing: bool) = "Dispose";
            virtual(1) fn Finalize();
            virtual(11) fn GetService(service: __il::Gc<crate::System::Type>) -> __il::Gc<__il::Il2CppObject>;
            ctor fn New();
            virtual(3) fn ToString() -> __il::Gc<__il::Il2CppString>;
            inst fn _ctor() = ".ctor";
            virtual(8) fn get_CanRaiseEvents() -> bool;
            inst fn get_CanRaiseEventsInternal() -> bool;
            inst fn get_DesignMode() -> bool;
            virtual(9) fn get_Site() -> __il::Gc<crate::System::ComponentModel::ISite>;
        }
    }
}
