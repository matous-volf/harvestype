mod source;

use source::{Harry, Terry};
use static_assertions::assert_type_eq_all;

assert_type_eq_all!(<Harry as Terry>::PotterWand, String);
assert_type_eq_all!(<Harry as Terry>::PotterLightningScar, char);
assert_type_eq_all!(<Harry as Terry>::AndMarvField0, bool);
