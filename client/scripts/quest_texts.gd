extends RefCounted
## What a request of an inhabitant says to the player, at each of its stages: a parcel to carry, with
## or without a reply to bring back, an item to find, or a band to drive away (specs/noyau/quete-du-colis-personnel.md).

const Amounts := preload("res://scripts/amounts.gd")
const DAY_MS := 86_400_000


## The parameters of every text of `quest`; `said` is the text of its stage.
static func params(texts, quest: Dictionary) -> Dictionary:
	var values := quest.duplicate()
	values["days"] = int(quest.get("delay_ms", 0)) / DAY_MS
	values["item"] = texts.text(str(quest.get("item", "")))
	if quest.has("reward_credits"):
		values["reward"] = Amounts.credit(int(quest.reward_credits), 0)
	else:
		values["reward"] = texts.text(str(quest.get("reward", "")))
	values["said"] = texts.text(str(quest.get("text", "")), values)
	return values


## Whom the player has to see next: the recipient of a parcel, the requester in every other case.
static func meets_recipient(quest: Dictionary) -> bool:
	return quest.get("stage") == "accepted" and entrusts_parcel(quest)


## Whether the requester has a parcel to entrust, rather than an item or a band to ask for.
static func entrusts_parcel(quest: Dictionary) -> bool:
	return not quest.has("item") and not is_hunt(quest)


## Whether a State asks for a band to be driven away.
static func is_hunt(quest: Dictionary) -> bool:
	return quest.has("target_band")


## What is said on the approach of the player.
static func hail(texts, quest: Dictionary) -> String:
	if quest.get("stage") == "offered":
		return texts.text("client.aboard.quest_hail")
	return texts.text("client.aboard.quest_recipient_hail" if meets_recipient(quest)
			else "client.aboard.quest_requester_hail", params(texts, quest))


## What is said in contact: the offer with its reward and the choices, or what is waited for.
static func contact(texts, quest: Dictionary) -> String:
	var values := params(texts, quest)
	if quest.get("stage") == "offered":
		var lines := [values.said, texts.text("client.aboard.quest_choice")]
		if quest.has("reward") or quest.has("reward_credits"):
			lines.insert(1, texts.text("client.aboard.quest_reward", values))
		return "\n".join(lines)
	var kind := "answer" if quest.get("stage") == "answered" else ("item" if quest.has("item") \
			else "parcel")
	if not ready(quest):
		return texts.text("client.aboard.quest_%s_missing" % kind, values)
	return "%s\n%s" % [texts.text("client.aboard.quest_%s_greeting" % kind, values),
			texts.text("client.aboard.quest_%s_deliver" % kind, values)]


## Whether the player carries what it has to hand over.
static func ready(quest: Dictionary) -> bool:
	return bool(quest.get("ready", true))
