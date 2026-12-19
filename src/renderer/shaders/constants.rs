pub const SHADERS: &str = concat!(
    include_str!("common.wgsl"),
    "\n",
    include_str!("sky.wgsl"),
    "\n",
    include_str!("field.wgsl"),
    "\n",
    include_str!("metal.wgsl")
);
