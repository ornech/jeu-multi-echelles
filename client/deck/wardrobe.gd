extends RefCounted
## Presentation of the clothing owned and worn in the server's aboard view.

var true_affiliation := ""
var true_type := ""
var worn_uniform := ""
var worn_type := ""
var last_uniform := ""
var owned_uniforms: Array[String] = []
var uniform_types := {}


func start(affiliation: String, kind: String = "") -> void:
	true_affiliation = affiliation
	true_type = kind
	worn_uniform = affiliation
	worn_type = kind
	last_uniform = affiliation
	owned_uniforms.clear()
	uniform_types.clear()
	if not affiliation.is_empty():
		owned_uniforms.append(affiliation)
		uniform_types[affiliation] = kind


func sync(uniforms: Array, outfit: String, kind: String) -> void:
	owned_uniforms.clear()
	uniform_types.clear()
	for uniform: Dictionary in uniforms:
		var name := str(uniform.get("name", ""))
		if name.is_empty():
			continue
		owned_uniforms.append(name)
		uniform_types[name] = str(uniform.get("kind", ""))
	if not worn_uniform.is_empty():
		last_uniform = worn_uniform
	worn_uniform = outfit
	worn_type = kind
	if not outfit.is_empty():
		last_uniform = outfit


func civilian() -> void:
	if not worn_uniform.is_empty():
		last_uniform = worn_uniform
	worn_uniform = ""
	worn_type = ""


func wear(affiliation: String) -> bool:
	if not owned_uniforms.has(affiliation):
		return false
	worn_uniform = affiliation
	worn_type = str(uniform_types.get(affiliation, ""))
	last_uniform = affiliation
	return true


func toggle_civilian() -> void:
	if worn_uniform.is_empty():
		wear(last_uniform)
	else:
		civilian()


func take_from_dead(affiliation: String, victim_dead: bool, kind: String = "") -> bool:
	if not victim_dead or affiliation.is_empty():
		return false
	if not owned_uniforms.has(affiliation):
		owned_uniforms.append(affiliation)
		uniform_types[affiliation] = kind
	return true


## The faction a stranger infers from clothing alone, never the character's true affiliation.
func seen_affiliation(visible: bool) -> String:
	return worn_uniform if visible else ""
