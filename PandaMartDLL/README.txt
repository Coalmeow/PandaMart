PandaMart | Private transport and household services
Local test build for VODKA 0.7.0 and game build 1794606036
Offline story mode only

Install the DLL

Close the game and back up your configuration and save files.
Use stock VODKA with Native mods enabled. Copy the mods folder from
this package beside vodka.exe. Allow the two mods folders to merge.
These three items belong together.

    mods\phonemod.dll
    mods\pandamart.ini
    mods\catalog\

Keep one copy of the plugin. Move any earlier phonemod.asi out of your
mods folders. If you have custom prices, merge them into pandamart.ini.
Check an older phonemod.ini for LARP_SHOP=0 or PHONEMOD_PHONE_SCREEN=0
if the phone app does not appear.

Switching from the older PandaMart edition
Use a separate stock VODKA installation. Keep your original files as a
backup. The older executable already contains the mod and intercepts both
stick clicks. Loading this DLL there can run the mod twice.

The DLL does not change driver settings. No driver files are supplied.
Press L3 and R3 together for the game's Focus action. F10 opens settings.

Open your phone and press Y on the home screen for PandaMart.
Use the D-pad to move, A to choose and B to go back.

Private transport

Set a waypoint before calling. Choose Vehicles, then Private transport.
Only one trip can be active. Both rides are free in this build. Reopen the
service to cancel.

Chauffeur
Stand on foot near a road. Choose a destination at least 50 m away. Traffic
can delay the car. Walk up to the stopped car and hold Y at the prompt.
The driver uses a road near your marker. A blocked street can end a ride early.

Helicopter pickup
Call from open ground. Set a marker at least 100 m away. Wait until the
helicopter lands. Hold Y within 15 m to board. The pilot needs a clear area
at both ends. If there is no clear landing site near the waypoint, the
pilot can return to the pickup point. Stay clear of the rotor when boarding.

Valet
Open an owned car's listing and choose Call valet. Check the selection in
My Vehicles. For two cars of the same model, choose the right one yourself.
Check your remaining credits or any fee. Choose Request to confirm delivery.

Pegassi Penthouse
Open Customize at your penthouse and hire the butler. The default one-time
price is $50,000. Find him in the gym and hold Y at the prompt for a meal,
cleanup, restored health and stamina, and a report on uncollected income.

Cruise ship
Book a voyage with the captain. Use the left stick to walk near the center
of the upper deck while underway. The sailing model has a limited walking
area. The full ship and its detailed rooms stay at the port.
To use the previous behavior in the DLL,
put LARP_CRUISE_WALK=0 on its own line in phonemod.ini beside the DLL.

Vice Dock parking lot
The first 50 bays cost $1,500,000. Another 50 cost $1,000,000. Prices are
configurable. The lot accepts street vehicles. Owned cars stay in My Vehicles.
Open the lot's vehicle list to sort by bay, model or plate. On Search, press
left or right to choose a character, A to add it and B to erase it. Select
a vehicle to mark its bay. Use the shoulder buttons to move through the list.

Your saves

Back up the game save and PandaMart files together before switching versions.
The built-in version uses 7952987A\larp-mod in the loader's data folder.
The DLL uses phonemod-saves under LARP_DATA_DIR when set. Otherwise it writes
beside the DLL. The first time you open a slot without a DLL record, the DLL
can read the built-in state. A normal game save writes the DLL record.
An existing DLL record takes priority. The two versions do not sync later
changes. Keep both the state and lot files for each slot.

The included source.zip contains the source for this build. See NOTICE.txt
and the license files for credits. Game files and stock VODKA dependencies
are not included.
