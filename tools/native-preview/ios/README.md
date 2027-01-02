# The layout engine a gate asks on this platform

SwiftUI's own layout, measured against the solver's. `write-main.py` turns what the solver says
it drew — the geometry report and the stand-ins beside it — into a programme that lays each
component out through SwiftUI and prints the size it settles on; `tools/verify-native-ios.sh`
compiles that against the project's own generated source and reads the answers back.

It runs on a Mac rather than on a phone, through AppKit's hosting view: the engine is SwiftUI's,
the font metrics are the desktop's, and what it proves is that the arrangement agrees. A phone
and a simulator are still to come, and the gates that need them say so.

Only components the compiler can take alone are measured: one that draws anything the
application owns is the application's to measure, and one whose property wants a colour or a text
style the caller chooses is not this harness's to invent. Everything else is held to the solver,
with the differences somebody looked at named in the project's own allowed file.

Run it as `sh tools/verify-native-ios.sh [root] [generated] [allowed]`; with nothing said it
reads the regression baseline and the allowed file beside this one.
