/// Declares an identifier for every entry of a table of game content, with `ALL` and `info()`.
macro_rules! catalogue {
    ($(#[$meta:meta])* $name:ident: $info:ty { $($id:ident => $entry:expr,)+ }) => {
        $(#[$meta])*
        #[derive(
            Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash,
            serde::Serialize, serde::Deserialize,
        )]
        pub enum $name {
            $($id),+
        }

        impl $name {
            pub const ALL: [Self; [$(stringify!($id)),+].len()] = [$(Self::$id),+];

            pub fn info(self) -> $info {
                match self {
                    $(Self::$id => $entry,)+
                }
            }
        }
    };
}

pub(crate) use catalogue;
