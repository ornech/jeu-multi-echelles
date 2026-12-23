extends Node3D
## A projectile that strikes a hull: a burst of light that lights the metal around it, sparks thrown
## off, and a molten mark that cools down. It hides itself when it is over.

const FLASH_S := 0.3
const MARK_S := 3.0
const SPARKS_S := 0.9

var _light := OmniLight3D.new()
var _core := MeshInstance3D.new()
var _mark := MeshInstance3D.new()
var _sparks := GPUParticles3D.new()
var _age := MARK_S


## `halo` is the texture of a soft light; `scale_m` the size of the burst.
func _init(halo: Texture2D, scale_m: float) -> void:
	_light.light_color = Color(1.0, 0.74, 0.45)
	_light.omni_range = scale_m * 5.0
	_light.omni_attenuation = 1.2
	add_child(_light)
	_core.mesh = _quad(scale_m * 4.0)
	_core.material_override = glowing(halo)
	# Clear of the hull, which would otherwise hide half of it.
	_core.position.z = scale_m * 1.2
	add_child(_core)
	_mark.mesh = _quad(scale_m * 0.9)
	_mark.material_override = glowing(halo)
	_mark.position.z = scale_m * 0.3
	add_child(_mark)
	_sparks.amount = 26
	_sparks.lifetime = SPARKS_S
	_sparks.one_shot = true
	_sparks.explosiveness = 1.0
	_sparks.emitting = false
	_sparks.visibility_aabb = AABB(Vector3.ONE * -scale_m * 12.0, Vector3.ONE * scale_m * 24.0)
	var throw := ParticleProcessMaterial.new()
	throw.direction = Vector3.BACK
	throw.spread = 70.0
	throw.gravity = Vector3.ZERO
	throw.initial_velocity_min = scale_m * 1.5
	throw.initial_velocity_max = scale_m * 9.0
	throw.scale_min = 0.4
	throw.scale_max = 1.0
	throw.color_ramp = _cooling()
	_sparks.process_material = throw
	var spark := glowing(halo)
	spark.vertex_color_use_as_albedo = true
	spark.billboard_mode = BaseMaterial3D.BILLBOARD_PARTICLES
	var grain := _quad(scale_m * 0.3)
	grain.material = spark
	_sparks.draw_pass_1 = grain
	add_child(_sparks)
	hide()


## Strikes at `at`, in the frame of the parent, the sparks thrown towards `out`.
func strike(at: Vector3, out: Vector3) -> void:
	position = at
	if out.length_squared() > 0.0:
		basis = Basis.looking_at(-out, Vector3.UP if absf(out.normalized().y) < 0.99 else Vector3.BACK)
	_age = 0.0
	show()
	_sparks.restart()
	_show_age()


func _process(delta: float) -> void:
	if not visible:
		return
	_age += delta
	visible = _age < MARK_S
	_show_age()


func _show_age() -> void:
	var left := maxf(1.0 - _age / FLASH_S, 0.0)
	_light.visible = left > 0.0
	_light.light_energy = 14.0 * left * left
	_core.visible = left > 0.0
	_core.scale = Vector3.ONE * (0.6 + 0.4 * left)
	(_core.material_override as StandardMaterial3D).albedo_color = Color(1.0, 0.9, 0.75, left)
	# White hot, then orange, then a dull red.
	var heat := pow(1.0 - minf(_age / MARK_S, 1.0), 1.6)
	(_mark.material_override as StandardMaterial3D).albedo_color = \
			Color(1.0, 0.25 + 0.6 * heat * heat, 0.08 + 0.5 * pow(heat, 4.0), heat)


## A light added to what is behind it, turned to the eye.
static func glowing(halo: Texture2D) -> StandardMaterial3D:
	var material := StandardMaterial3D.new()
	material.shading_mode = BaseMaterial3D.SHADING_MODE_UNSHADED
	material.transparency = BaseMaterial3D.TRANSPARENCY_ALPHA
	material.blend_mode = BaseMaterial3D.BLEND_MODE_ADD
	material.billboard_mode = BaseMaterial3D.BILLBOARD_ENABLED
	material.billboard_keep_scale = true
	material.albedo_texture = halo
	return material


## A soft disc of light, white at its heart and nothing at its edge.
static func halo_texture() -> GradientTexture2D:
	var fade := Gradient.new()
	fade.set_color(0, Color(1.0, 1.0, 1.0, 1.0))
	fade.set_color(1, Color(1.0, 0.55, 0.3, 0.0))
	fade.add_point(0.12, Color(1.0, 0.92, 0.8, 0.75))
	fade.add_point(0.4, Color(1.0, 0.7, 0.42, 0.16))
	var disc := GradientTexture2D.new()
	disc.gradient = fade
	disc.fill = GradientTexture2D.FILL_RADIAL
	disc.fill_from = Vector2(0.5, 0.5)
	disc.fill_to = Vector2(1.0, 0.5)
	disc.width = 128
	disc.height = 128
	return disc


static func _quad(side: float) -> QuadMesh:
	var quad := QuadMesh.new()
	quad.size = Vector2(side, side)
	return quad


static func _cooling() -> GradientTexture1D:
	var fade := Gradient.new()
	fade.set_color(0, Color(1.0, 0.95, 0.85, 1.0))
	fade.set_color(1, Color(0.8, 0.15, 0.05, 0.0))
	fade.add_point(0.4, Color(1.0, 0.6, 0.25, 0.9))
	var ramp := GradientTexture1D.new()
	ramp.gradient = fade
	return ramp
