use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+DayOfWeek")]
cordl_type! {
    #[il2cpp("System", "DayOfWeek")]
    enum DayOfWeek: i32 {
        Friday = 5i32,
        Monday = 1i32,
        Saturday = 6i32,
        Sunday = 0i32,
        Thursday = 4i32,
        Tuesday = 2i32,
        Wednesday = 3i32,
    }
}
