pub fn icon(key: &str) -> String {
    let d=match key{
 "route"=>"M5 8a3 3 0 1 0 0-6 3 3 0 0 0 0 6Zm14 14a3 3 0 1 0 0-6 3 3 0 0 0 0 6ZM8 5h9a3.5 3.5 0 0 1 0 7H7a3.5 3.5 0 0 0 0 7h9",
 "book"=>"M12 6Q7 3 2 5v14q5-2 10 1 5-3 10-1V5Q17 3 12 6v14",
 "cube"=>"m12 2 9 5v10l-9 5-9-5V7zM3 7l9 5 9-5m-9 5v10M7.5 4.5l9 5",
 "cap"=>"m2 9 10-5 10 5-10 5zM6 11v5q6 5 12 0v-5m4-2v7",
 "save"=>"M6 3h12a1 1 0 0 1 1 1v17l-7-5-7 5V4a1 1 0 0 1 1-1Z",
 "help"=>"M22 12a10 10 0 1 1-20 0 10 10 0 1 1 20 0ZM9 9a3 3 0 1 1 4 3q-1 .5-1 2m0 3h.01",
 "fk"=>"M3 20h10M5 19v-3a3 3 0 1 1 6 0v3m-4-6 3-7m1 7 2-5m0-1 5 4m-3-7 6 5m-2 3 2-3m-2 3 1 2m-5-3 1 2M15 5a2.5 2.5 0 1 1-5 0 2.5 2.5 0 1 1 5 0Z",
 "ik"=>"M20 12a8 8 0 1 1-16 0 8 8 0 1 1 16 0ZM2 12h5m10 0h5M12 2v5m0 10v5M14 12a2 2 0 1 1-4 0 2 2 0 1 1 4 0Z",
 "jac"=>"M8 3H4v18h4m8 0h4V3h-4M9 9h.2m5.6 0h.2m-6 6h.2m5.6 0h.2",
 "dyn"=>"M2 12h5L10 3l4 18 3-9h5",
 "reset"=>"M3 4v6h6M3.5 10a9 9 0 1 1 1 7",
 "arrow"=>"M5 12h14m-6-6 6 6-6 6",
 "down"=>"m6 9 6 6 6-6",
 "expand"=>"M9 4H4v5m11-5h5v5m0 6v5h-5m-6 0H4v-5",
 "fit"=>"M8 3H5a2 2 0 0 0-2 2v3m13-5h3a2 2 0 0 1 2 2v3m0 8v3a2 2 0 0 1-2 2h-3m-8 0H5a2 2 0 0 1-2-2v-3m10-4a1 1 0 1 1-2 0 1 1 0 1 1 2 0",
 "plus"=>"M5 12h14M12 5v14","minus"=>"M5 12h14","play"=>"M6 4v16l14-8z","pause"=>"M6 5h4v14H6zm8 0h4v14h-4z",
 "step"=>"M5 5v14l10-7zM19 5v14","sliders"=>"M3 6h6m4 0h8M3 18h10m4 0h4M3 12h2m4 0h12M13 6a2 2 0 1 1-4 0 2 2 0 1 1 4 0Zm-4 6a2 2 0 1 1-4 0 2 2 0 1 1 4 0Zm8 6a2 2 0 1 1-4 0 2 2 0 1 1 4 0Z",
 "menu"=>"M3 5h18M3 12h18M3 19h18","close"=>"m5 5 14 14M5 19 19 5","check"=>"m4 12 5 5L20 6",
 "plot"=>"M4 3v17h17M7 14l4-5 4 3 5-7",
 "grid"=>"M3 4h18v16H3zM3 10h18M9 4v16m6-16v16M3 15h18",
 "mouse"=>"M5 9a7 7 0 0 1 14 0v6a7 7 0 0 1-14 0zM12 6v4",
 "eye"=>"M2 12q10-15 20 0Q12 27 2 12Zm13 0a3 3 0 1 1-6 0 3 3 0 1 1 6 0Z",
 _=>"M5 12h14"
 };
    format!("<svg class='icon' aria-hidden='true' viewBox='0 0 24 24' fill='{}' stroke='currentColor' stroke-width='1.8' stroke-linecap='round' stroke-linejoin='round'><path d='{d}'/></svg>",if matches!(key,"play"|"pause"|"step"){"currentColor"}else{"none"})
}
