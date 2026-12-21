use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Threading+Tasks+UnobservedTaskExceptionEventArgs")]
cordl_type! {
    #[il2cpp("System.Threading.Tasks", "UnobservedTaskExceptionEventArgs", feature = "System+Threading+Tasks+UnobservedTaskExceptionEventArgs")]
    class UnobservedTaskExceptionEventArgs: crate::System::EventArgs {
        fields {
            pub m_exception: __il::Gc<crate::System::AggregateException>,
            pub m_observed: bool,
        }
        methods {
            ctor fn New(exception: __il::Gc<crate::System::AggregateException>);
            inst fn _ctor(exception: __il::Gc<crate::System::AggregateException>) = ".ctor";
        }
    }
}
