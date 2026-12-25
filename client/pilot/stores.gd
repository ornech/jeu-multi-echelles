extends RefCounted
## What the stocks of a place look like from outside: a container to each started load of a good, in the
## colour of the good, and a tank to each started load of those that flow.

## The colours of the containers, then of the tanks, a place of `stocks` ({good, stock_kg}) shows, with
## the `settings` of the bases (pilote.json), at most `most` of each. Beyond, every good keeps its share.
static func shown(stocks: Array, settings: Dictionary, most: Vector2i) -> Array[PackedColorArray]:
	var stacked := PackedColorArray()
	var held := PackedColorArray()
	for stock: Dictionary in stocks:
		var look: Dictionary = settings.goods.get(str(stock.good), {})
		var colour := Color(str(look.get("colour", "#8a8a86")))
		var flows := bool(look.get("tank", false))
		var load := float(settings.tank_kg if flows else settings.container_kg)
		for one in ceili(float(stock.stock_kg) / load):
			if flows:
				held.append(colour)
			else:
				stacked.append(colour)
	return [_share(stacked, most.x), _share(held, most.y)]


static func _share(colours: PackedColorArray, most: int) -> PackedColorArray:
	if colours.size() <= most:
		return colours
	var kept := PackedColorArray()
	for one in most:
		kept.append(colours[one * colours.size() / most])
	return kept
