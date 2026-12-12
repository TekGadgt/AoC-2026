use laravel::prelude::*;

use crate::http::handlers::days;

pub fn routes(route: &mut Router) {
    route.get("/", days::index);
    route.get("/days/{day}", days::show);

    route.fallback(async || laravel::abort(404));
}
