extends RefCounted
## The client's own log, with the server's categories (`network`, `query`, `intent-sent` against
## the server's `intent-received`, `fact-emitted`) plus `action` for what the player does, so that
## a client line and a server line read the same way:
##
##   [category] HH:MM:SS.mmm tick=N message
##
## The time is UTC to the millisecond, like the server's, and `tick` is the tick of the last view
## received. Always printed, and safe to call from the cargo thread. Never carries a key.

static var tick := -1


static func write(category: String, text: String) -> void:
	var now := Time.get_unix_time_from_system()
	print("[%s] %s.%03d tick=%d %s" % [category,
			Time.get_time_string_from_unix_time(int(now)), int(now * 1000.0) % 1000, tick, text])
