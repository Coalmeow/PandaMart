PANDAMART for VODKA (2026-12-13)

PandaMart is an app on your phone. It sells vehicles, garages, homes and businesses.
Once you own a business, it also sells the operations of a drug empire.
Everything runs offline in story mode.

This build is VODKA v0.7.0 with PandaMart built in. VODKA, by skuza, is a fork of larp:
https://github.com/skuza-oss/vodka


WHAT YOU NEED

  - Your own copy of the game, in a folder of its own.
  - Windows 10 or 11, 64-bit, with its own PowerShell.
  - A processor with AVX2.
  - A graphics card with Direct3D 12. VODKA is tested on NVIDIA RTX cards.

PandaMart has its own vodka.exe in bin\. It uses your game folder, and your saves and shader cache in VODKA's
own folders. VODKA and larp use the same folders.


INSTALL

  1. Unpack this folder anywhere outside the game folder, for example to your desktop.
  2. Open options.ini in Notepad.
  3. After game_dir =, write the folder that holds game_scarlett_master.exe.
  4. If your saves or your shader cache are not in VODKA's own folders (%LOCALAPPDATA%\larp\data and
     %LOCALAPPDATA%\larp\cache), write their folders after data_dir = and cache_dir =.
  5. If you have NVIDIA DLSS, write the folder of your own nvngx_dlss.dll after dlss_dir =.
     DLSS is not included. Without it, the game plays without DLSS.
  6. After licenses =, write the add-ons you own.
  7. Save options.ini.

Back up your saves before the first start. PandaMart keeps its own file beside them, in a folder named larp-mod.


START THE GAME

  1. Double-click Play-PandaMart.cmd.
  2. Load your game as usual.

If a line in options.ini is wrong or a folder is missing, the window says which line and stops.


OPEN PANDAMART

  1. Press d-pad UP to take out your phone.
  2. On the home screen, move to the panda icon at the end of the bottom row.
  3. Press A. PandaMart opens on the phone.

You get to the panda icon with RIGHT from Settings, or DOWN from the row above.
Y on the home screen opens PandaMart too.

PandaMart's first page has six tabs: Vehicles, Homes, Businesses, Drugs, Bribes and Guards.
Each item's page shows its photo, a line about it, its facts and its buttons. The chosen button is the
green bar: A presses it.

  LB / RB, Left / Right   On the first page, change tab.
  Up / Down               Move. Hold to move faster.
  Left / Right, LB / RB   In a list, jump a page.
  A                       Open, or buy with the chosen button.
  B                       Go back. On the first page, B closes PandaMart.

  Tab         What is on it
  ----------  ------------------------------------------------------------------------------
  Vehicles    Cars, motorcycles, trucks, boats (with the yachts and the cruise ship), helicopters, planes.
  Homes       Homes and garages, with their Customize pages and house staff.
  Businesses  Businesses and their Upgrades pages.
  Drugs       The operations of the empire. It shows them after you own a business.
  Bribes      Clear your wanted level, have the police look away, or clear the road to your waypoint.
  Guards      Bodyguards.


WHAT YOU CAN BUY

  Group          What happens after you buy
  -------------  -------------------------------------------------------------------------------
  Vehicles       Cars, motorcycles, bicycles, trucks, vans, boats, helicopters and planes.
                 The vehicle parks in a free spot in one of your garages. It is in My Vehicles.
                 Two yachts, with a crew and deck furniture to buy on their pages.
                 A cruise ship, in Boats, with a captain, a terrace, a gym and a crew to buy on its page.
  Garages        The game treats the garage as yours: map blip, open door, parking.
                 Eight garages the game gives no price cost $8,000 to $45,000 here, in the game's range.
                 Domestic Timbers Garage and 7th Avenue Garage have a Customize page: a steel shelf ($800),
                 a tool cabinet ($1,200) and a bench vice and grinder ($900). A garage poster comes free.
                 The parking lot on the Vice Dock car park, $1,500,000 for 50 bays: see THE PARKING LOT.
  Homes          Nine homes, each with a door at a real building and a furnished inside. Prices:
                 Leonida Keys Trailer $45,000, Port Gellhorn Motel Room $60,000, Port Gellhorn Motel Suite
                 $60,000, Bayside Apartment $180,000, Key Lento House $350,000, Watson Bay House $400,000,
                 Key Lento Beach House $650,000, Vice Seven Condo $850,000, Pegassi Penthouse $2,500,000.
                 A home comes with its bed. Buy a fridge, kettlebells and more on its Customize page.
                 On a home's Customize page you can also hire house staff: a housekeeper in every home but the
                 trailer (room service in the two motel rooms), and a cook in the condo.
  Bodyguards     Up to three guards who follow you, ride in your car and fight anyone who attacks you.
                 Doorman $5,000, security detail $20,000, private contractor $75,000, plus a daily wage.
  Businesses     Seven businesses. Each earns money every in-game day and keeps up to two days of it.
                 Each business and operation you own has an Upgrades page with three upgrades.
  Empire         Five operations. Shown after you own a business.

Each item has a price. Items you own say "Yours".
"Price" on the first page switches between the game's price and free.
"Sort" at the top of each list sorts by name or by price.
The money line at the top is your bank money, the same figure as the game's money display.
If you do not have enough money, nothing is taken and PandaMart says how much you are short.


USE WHAT YOU BOUGHT

Homes and garages:
  1. Go to the door on foot. The game's prompt "Y Enter" shows.
  2. Hold Y. You go inside.
  3. Inside, hold Y to come back out.

In your home:
  - At the bed, hold Y ("Sleep and save"). A line shows the time now and "Sleep until", 8 hours ahead
    (sleep_hours in pandamart.ini).
    Press Left or Right to change the hour, A to sleep, B to go back without sleeping.
    He lies back against the headboard with his phone, the way he rests in the game's own beds, and the camera
    shows him from the foot of the bed. After a few seconds the screen fades, the clock moves on to the hour you
    chose (the next day if it is earlier than now), your health fills up and the game saves: "You slept until 1:00 am."
    Then he gets up. The save takes $1 of your money (the game saves after a change of money).
    Press B while he lies there to get up without sleeping: "You got up."
    This works the same in every home and on the cruise ship's terrace.
  - At a fridge you bought, hold Y to eat. 15 minutes pass and your health fills up.
  - The kettlebells, the treadmill and the bench press you buy run the game's own exercises:
      kettlebell   press Y, then pull LT and RT together to lift; hold B to put it down.
                   The first is 35 lb, the second 53 lb.
      treadmill    press Y, pick a level with Up/Down and A, then press A on the ring; hold B to get off.
      bench press  press Y, pick the weight with A, then pull LT and RT together to lift; hold B to get up.
    The game counts your reps, uses your stamina and gives its own fitness gains.
  - Stash: in PandaMart, open a home you own and select "Make it your main home".
    In that home, hold Y at the stash spot to put money in or take it out. The pile grows with the amount.

Customize (fixtures for a home you own):
  1. In PandaMart, open the home's page and select Customize.
  2. Each row says what it is and what it costs. Press A to buy.
  3. If you are inside, it is in place at once. It stays with the home.
In the condo, the kettlebells and the treadmill share one corner. Buying one takes the other out.

Businesses:
  Delights Cabaret, the strip club in Port Gellhorn, is one of them. Its street door stays shut:
  as its owner, hold Y at the door to go in, at any hour. Its takings wait inside, by the pool tables.
  On its page you can make it private: other customers stay out while you are inside.
  The bartender and the dancers on the stage stay, and the dancers keep dancing.
  1. Go to the business on foot. The prompt shows what you can collect.
  2. Hold Y to collect the money.

Yachts:
  1. Buy the Yakuruna yacht or the Dibnah yacht in Boats. It is not brought to you yet.
  2. On the phone, open My Vehicles, select the yacht and select Request. Do this on land.
  3. The yacht goes to open water by the Dalton Island marina, or off the Keys if that is nearer.
     If you are on foot, you stand on the jetty while it settles, then you are put aboard.
     If you are driving, it waits at the berth, held still, until you are within 200 m of it.
  4. On the yacht's page in PandaMart, Crew hires a deckhand, a bartender and a steward,
     and Deck buys sunbeds, a dining table or a lounge table. They are aboard whenever you are near it.
  5. Beside the bartender, hold Y to have a drink. Your health fills up.

Cruise ship:
  1. Buy it in Boats. It waits in open water south of Fisher Island.
  2. Select it again in PandaMart and press Go aboard. You stand on its top deck. The captain stands beside the helm.
  3. Hold Y at the helm to drive it yourself, with the camera far behind. Press Y to stop.
  4. To let the captain sail it, open the ship's page and choose a place under "Sail to": south of Fisher Island,
     the open sea, east of Fisher Island, off Dalton Island, off the Keys or Port Vice City harbour.
     He sails at 12 m/s and steers round shallow water. Choose the place again to skip to the arrival.
     If he cannot get through, he stops and says so. Off Dalton Island he stops east of the island's causeway.
     For the harbour he sails to the deep water off the city's east shore. From there a harbour pilot takes her in,
     with a short fade, to the basin beside the docked cruise ship, and out again the same way when you leave.
  5. A few steps from the helm, hold Y to go below. After a short fade you stand in the cabin corridor of the game's
     own cruise ship, moored at Port Vice City.
     The corridor's lifts are the game's own. Press Y at a lift's call button, step in, press Y at the buttons and
     choose a floor with A. They go up to the 14th floor, where a door leads out to the running track and the
     stairs deck.
     PandaMart's lines below decks, each with a short fade:
       Cabin corridor                Hold Y   Up to your ship's deck
       Stairs deck                   Hold Y   Go to the sun deck
       Sun deck, by the bar          Hold Y   Up to your ship's deck
       Sun deck, north side          Hold Y   Go to deck 4
       Sun deck, after end           Hold Y   Go to the helipad
       Deck 4 lift lobby             Hold Y   Lift to the cabins
       Helipad                       Hold Y   Up to your ship's deck
     The ship sails on while you are below. The pool deck's pool is drained, with barriers round it.
  6. The ship's page also sells three packs:
     Owner's terrace, $1,500,000: a terrace on the sun deck with a king-size bed (sleep there to save), a minibar,
       a hot tub, two sunbeds and a sofa under parasols. The steward in the cabin corridor takes you up to it.
     Sun deck gym, $100,000: a treadmill, a bench press and kettlebells, with the game's own exercises
       (see Homes for the buttons).
     Crew, $750,000: a bartender (a drink), a steward, a receptionist (a coffee) and a housekeeper (a meal).
  7. Beside the captain, hold Y to go ashore, or press Go ashore in PandaMart. You go to the Dalton Island jetties.

Bodyguards:
  1. In PandaMart, open Bodyguards and choose a guard.
  2. Press A on "Hire a doorman" (or the guard you chose). The fee is taken and he walks to you.
  3. Hire up to three. Each guard's page says how many you have.
  4. On the Bodyguards page, "Wait here" makes them stay where they are. "Follow me" calls them back.
  5. On the Bodyguards page, "Dismiss guard 1" (2, 3) lets a guard go. No money comes back.

  - They follow you on foot and get into your car with you. They get out when you do.
  - They keep their weapons put away while they follow. If someone attacks you, they draw and fight.
  - They never start a fight, and they do not raise your wanted level.
  - Wages are taken from your bank money at midnight, in-game. Doorman $250, security detail $750,
    private contractor $2,500 a day.
  - If you cannot pay, the guard with the highest wage leaves.
  - A guard who is killed is gone. Hire a new one in PandaMart.

Where your bodyguards wait:
  - They do not come into your homes, your garages or a business you enter by its door. They wait outside.
  - They do not come aboard your yacht or your cruise ship. They wait ashore.
  - They step away during a cutscene or a mission and come back after it.
  - When you come out, they are with you again within a few seconds.

Upgrades (businesses and operations you own):
  1. In PandaMart, open the business or operation you own.
  2. Select Upgrades. Its page lists three upgrades with their text and price.
  3. Press A on an upgrade to buy it. Its effect starts at once.

  - A business has two upgrades that raise its daily takings by a quarter each, and a night safe.
    The second needs the first. With the night safe, takings wait four days instead of two.
  - An operation has a bulk supplier (supplies cost a fifth less), premium product (buyers pay a tenth more)
    and a bigger stockroom (a quarter more stock and supplies).
  - The business's page then says what it earns a day and how many days its takings wait.

Customize a garage (Domestic Timbers Garage, 7th Avenue Garage):
  1. In PandaMart, open Garages, then the garage you own, then Customize.
  2. Press A on a row to buy it. If you are inside, it is in place at once.
  - The steel shelf clears the boxes and loose toolboxes from its corner.
  - The tool cabinet comes with a socket set, a tool board with hand tools and a trolley jack.

House staff:
  1. In PandaMart, open the home you own, then Customize.
  2. Press A on Housekeeper (Room service in the motels) or Cook. The fee is taken once. There is no wage.
  3. Go into the home. The person stands at their place whenever you are there.
  4. Stand beside them and hold Y.

  Housekeeper   $20,000 (Key Lento House, Bayside Apartment, Watson Bay House), $30,000 (Vice Seven Condo,
                Key Lento Beach House), $40,000 (Pegassi Penthouse). Hold Y to have a meal:
                15 minutes pass and your health fills up.
  Room service  $5,000 in Port Gellhorn Motel Room and Motel Suite. Hold Y for a meal, as above.
  Cook          $30,000 in Vice Seven Condo. Hold Y beside him to have a meal.
                With a cook, the housekeeper tidies up instead: "The rooms are tidy."

Bribes:
  1. In PandaMart, open the Bribes tab.
  2. Choose "Clear wanted level", "Police look away" or "Clear the road".
  3. Press A on its button to pay.

  Clear wanted level   Your wanted level is gone at once, and the police leave you alone for 30 seconds
                       to get away. One star costs $5,000; each star more doubles it:
                       $10,000, $20,000, $40,000, $80,000. If you are not wanted, it says so.
  Police look away     $25,000. For 5 minutes the police ignore you and you cannot become wanted.
                       "The police will look away for 5 minutes." shows when it starts,
                       "The police are watching again." when it ends. Its page shows the time left.
                       Clear your wanted level first: it cannot be bought while you are wanted.

  Clear the road       Set a waypoint on the map first. The police close the side streets on the way to
                       your marker with their vehicles, an officer standing by each, keep traffic off the
                       road ahead and ignore you until you get there. $5,000 and $10 a metre to the marker,
                       at most $60,000; the page shows the distance and the price. The marker must be at
                       least 100 m away. "The road to your marker is clear." shows when it starts,
                       "The road is open again." when you reach the marker, remove it, or run out of time
                       (about 1 minute plus 1 minute for every 600 m, 10 minutes at most).

  - Bribes are not offered during a mission.
  - A row that cannot be used now says why (for example "Not wanted").

Stamina from working out:
  - The game's own exercises at the kettlebells, treadmill and bench press give the game's own fitness gains.
  - At the Work out spots (Pegassi Penthouse's power rack and dumbbell rack, where the game has no exercise),
    the first Work out each game day raises your stamina by 2 points (of 100) for good.
    The line says what you gained: "Your stamina rose from 50 to 52."
  - More Work outs that day pass time and refill stamina, but do not raise it.
  - The game keeps the raised stamina in its own save. It stays without the mod.

Operations (the empire):
  1. In PandaMart, select Empire and buy an operation.
  2. On its page, buy supplies. It makes stock while supplies last.
  3. Go to the operation on foot. The ready stock lies there in a pile.
  4. The first time, hold Y at the operation to take a Stash Bag.
  5. Press Y at the pile to pick them up one at a time, as anywhere in the game.
  6. Take the Stash Bag to a buyer on the map. Hold Y to sell.
     A sale takes everything you carry, every product at once.

At the warehouse (half bricks of cocaine) and the lab (bags of ecstasy), hold Y at the pile, as the game's prompt shows.
The pile shows up to 50 at a time. As you pick them up, more come out until the stock is gone.
What you carry goes into the Stash Bag, as the game's own drug items.
You can also sell at the operation, for less. Empire, then Summary, in PandaMart shows the totals.


THE PARKING LOT

Buy the parking lot
  1. Open PandaMart on your phone.
  2. Go to Homes, then Garages, and choose Parking lot.
  3. Press A on "Buy for $1,500,000".
  The parking lot has 50 bays on the Vice Dock car park. "Add 50 bays for $1,000,000" on its page makes it 100.

Park a vehicle
  1. Drive into the parking lot and stop.
  2. Hold Y when the line "Hold Y   Park this vehicle here" shows.
  You get out. The vehicle goes to the nearest free bay.
  Only vehicles you do not own can be parked. A vehicle listed in My Vehicles is refused and stays there.
  Boats and aircraft cannot be parked.

Take a vehicle out
  1. Walk to the vehicle in its bay.
  2. Get in.
  It is a street vehicle again. It does not go into My Vehicles.

What a parked vehicle keeps
  Paint, every part, the plate, dirt, fuel and lights stay as they were.
  Dents, broken windows, broken doors and burst tyres are repaired.

Saves
  The parking lot and its vehicles are kept beside your save, in the larp-mod folder.
  Copy the larp-mod folder with your saves. If you do not, the parked vehicles are lost.
  If you load the save without the mod, the parked vehicles are not in the game. Load with the mod again and
  they are back.


CHANGING THE NUMBERS

PandaMart's numbers are in one file: pandamart.ini, in this folder beside Play-PandaMart.cmd.
It has the prices of everything PandaMart sells, the takings of the businesses, the drug prices,
the wages, the bribes and the times of sleeping, eating and working out.
Each number has a line above it: what it is, its unit, its default and the range it must be in.

  1. Quit the game.
  2. Open pandamart.ini in Notepad.
  3. Change the number after the = sign. Write money in whole dollars, for example 850000.
  4. Save the file.
  5. Start the game with Play-PandaMart.cmd.

To go back to PandaMart's own numbers, delete pandamart.ini.
To get a new copy of the file, run "bin\vodka.exe pandamart-ini pandamart.ini" in a command window in this folder.
It writes the file only if there is none.

  - 0 makes a price free.
  - A number outside its range is set to the nearest end of the range.
  - If PandaMart cannot read a line, it uses its own number for that key.
    logs\play.log names the line, for example:
    config: line 43: 'vice_seven_condo = abc' is not a number; using 850000
  - The new numbers count from the next start. Things you own stay yours. Your saves do not change.
  - Wages, takings and drug prices use the new numbers from then on.
    Takings that already wait at a business are counted again with the new takings a day.
  - The phone shows the new prices. PandaMart takes exactly the price the phone shows.
  - The prices in this README are PandaMart's own numbers.
  - "Price" on the first page still switches vehicles, homes and businesses to free.
  - The game's bank accounts still limit what you can pay: about $505,000 with them full.


IF SOMETHING GOES WRONG

  1. If the panda icon does not show, put the phone away and take it out again.
  2. If PandaMart still does not open, quit the game.
  3. Start it again with: Play-PandaMart.cmd -PlainList
  4. Open My Vehicles on the phone and press Y. A plain list of everything for sale opens.

If the game waits at "Account picker / Player", press A on your controller.
If a purchase is refused, read the line at the bottom of PandaMart. It says why.


THE NVIDIA DRIVER PROFILE

This build writes to the NVIDIA driver settings at each start, as VODKA does. On an NVIDIA card, vodka.exe
puts itself in a driver profile named larp and turns on that profile's larger shader heap. Windows allows the
write only when the game runs as administrator. Otherwise nothing changes, and play.log says so.

To undo it, delete the profile larp with NVIDIA Profile Inspector.


KNOWN LIMITS

Your saves:
  - The mod keeps your businesses, the empire, your stash, your homes' bought fixtures, your yachts' crew and
    furniture and your cruise ship in a file beside your saves, in the larp-mod folder.
  - Copy the larp-mod folder with your saves. If you do not, your businesses, operations, stash and fixtures are lost.
  - Cars, garages, homes and money are in the game's own save. They stay without the mod.
  - If you play these saves without the mod, the businesses, the empire, the stash and the furniture are not shown.
    A save made inside a home loads without the mod too; with the mod you start at that home's door.
    The next time you play with the mod, they come back as they were at your last save with the mod.
  - Your bodyguards, upgrades, garage options and house staff are kept in the larp-mod file with the rest.
  - Without the mod, guards and staff are not shown and upgrades do not count. They come back with the mod.

Money:
  - The game's bank accounts have limits: BuckMe $400,000, your other account $85,000, the wallet $20,000.
    With them full, about $505,000 in all: the beach house, the condo and the penthouse cost more than that.
  - Money the accounts cannot take stays with the business to collect later.
  - A sale that cannot be paid in now is owed. To pay it in, spend some money, then select Empire, then Summary.

Drugs you carry:
  - When you load a save while you carry drugs, the game moves your Stash Bag into your car's trunk.
    The mod moves it back to you within 20 seconds.
  - If your Stash Bag was left in a vehicle, taking a bag at an operation brings that bag back to you.
    You never get a second bag.
  - If you die or are cuffed, you lose the drugs you carry.
  - The game's money line for the bag values a pill at $790. Buyers pay less, about $335 a pill.

Prompts:
  - The mod's prompts are the game's own ("Y Enter", "Y Collect takings"), with the game's hold ring.
  - If a vehicle is within about 8 m, the prompt shows as a plain line instead. Hold Y works the same there.
    A tap of Y then gets you into the vehicle.

The phone:
  - While PandaMart is open, the game's "REMINDERS X / SELECT A / EXIT B" stays on screen. X does nothing there.
  - Some long names are cut short in the lists. The item's own page shows the whole name.
  - A few garages have no name in the game. PandaMart lists them as "Garage (NN)".
  - Vehicles the game never sells (helicopters, planes, service vehicles) cost $5,400, the price of a Sultan.
  - While the phone is out, the game takes boats, helicopters and planes for cars. Put the phone away first.

Homes:
  - In Bayside Apartment the fridge is the game's own. Press Y at it for the game's menu.
  - In Bayside Apartment the stash's cash pile lies under the bed by the neon arch, out of sight.
  - The game allows each piece one set and then a wait before the next; another piece works meanwhile.
  - While you are in a set, PandaMart's moves wait: "Put the weight down first (hold B)." (or "Get off the
    treadmill first", "Get up first"). Standing right beside the piece after a set can give the same line:
    step away.

Yachts and the cruise ship:
  - The crew stand at their posts. They do not walk or sit.
  - You walk through the deck furniture.
  - You can walk on the cruise ship only when it is stopped. Its top deck is the only deck of your own ship.
  - The cruise ship is driven by a hidden speedboat. It is as fast as one, a wide band of foam shows around it
    under way, and the game shows that boat's name (Speeder 700 GT) when you take the helm.
  - Going aboard far away can take about 10 seconds. The fade starts once your ship is there.
  - The forward and after parts of the top deck may not join on foot. The line on the stairs deck takes you to
    the sun deck.
  - Deck 4's own lifts come when called, but offer no floors. Use the lines.
  - Below decks is the moored ship at the port, so its windows show the port, not the sea.
  - Parts of the moored ship are off limits in the game. While you are below decks, PandaMart tells the ship's
    people to leave you alone, so its guards do not arrest you on the pool deck.
  - The police cannot see you below decks: a wanted level runs out about 10 seconds after you go below.
  - The last stretch into Port Vice City harbour, and out again, is a short fade, not sailed: no deep way in was found.
  - The helicopter on the helipad is locked. Hold X at its door to break in; you can fly it away.
    PandaMart then leaves your cruise ship where it is: "You left your cruise ship. It waits where you left it."
  - The terrace has no lamps of its own. At night the sun deck's own lights light it.
  - Asked for from a boat at sea, the game brings your yacht beside you, but PandaMart does not take it as yours:
    it is not moved to its berth and its crew and furniture do not come. Ask for it on land.
  - The cabins' key-card doors do not open. The terrace on the sun deck is the owner's private space.
  - A save made aboard the cruise ship loads without the mod with you on the nearest shore.
  - Without the mod, a yacht stays one of your vehicles, but its crew and furniture are not shown.
    The cruise ship is not shown at all. Both come back when you play with the mod again.
  - Stashed money is not in your bank. Take it out before you spend it.

Bodyguards:
  - Three at most.
  - They have no body armour. The game does not keep armour on them. The contractor has more health instead.
  - A guard who cannot reach your car within about 15 seconds is put in his seat.
  - After a long move (going ashore, the cruise ship's lift, a jump across the map) they come back
    about 6 seconds later.
  - A guard is made only where there is ground under him. If you are in the water, the ones still to come
    wait until you are on land.
  - When your yacht is delivered next to you, they step away a few seconds before you are put aboard.

Upgrades:
  - The game's bank accounts still limit what a collection can pay in. The rest waits at the business.
  - Long page titles are cut short, for example "Upgrades: Sunrise RV Park Trail...".

Garage options:
  - In Domestic Timbers Garage the game does not show a stored car in its spot.
  - The tool board stands a little off the wall. Closer to the wall the game does not draw it.

House staff:
  - Staff stay at their place. Housekeepers sweep, the cook wipes the counter and the cruise crew stand.
    They do not walk, sit or follow you.
  - The trailer has no staff: there is no free floor away from its other lines.
  - Only the condo has a cook.
  - The tidy-up is a line only. It does not change the home.
  - Hold Y within about 1.4 m of them. Farther away, another line of the home may show instead.

Bribes:
  - A fight between your guards and the police does not raise your wanted level, and a paid clear holds
    through it. A wanted level that returns within 30 seconds of a paid clear is cleared again for free.
  - "Police look away" ends when you load a save. It is not saved.
  - It stops your wanted level from rising. A crime of your own in front of police was not tested; a wanted level
    forced on you is cleared at once.
  - "Clear the road" ends when you load a save. It clears moving traffic ahead of you in a straight line toward the
    marker; parked cars stay. The price uses the straight-line distance, not the length of the roads.
  - The side streets are closed along the straight line to your marker, up to 8 of them. Where the line leaves the
    roads, fewer are closed.
  - The vehicles across the side streets are police riot vans, and the game's own patrol cars when one is nearby.
    All of them and their officers go when the road opens again.
  - After a wanted level is cleared, a red star and a red map can stay on screen for about a minute. That is the
    game's own fade-out: you are not wanted and the police do not chase you.

Beds:
  - The trailer's bed is part of the building: you sleep at once there, without lying down.
  - The game's own sleep menu (with its alarm) is only at the beds of the story's homes. The mod's beds
    use the line above instead.
  - In Watson Bay House the bed is a bunk bed: he lies flat in the lower bunk, with his legs raised.

Stamina:
  - The game's own exercises use your stamina; with little left, a lift does not count.
  - A stamina that is already at 99 or 100 gains at most 1 point.

Controllers:
  - A PlayStation controller needs SDL3.dll. It is not included. Put your own copy in bin\ beside vodka.exe.
  - With keyboard and mouse, VODKA shows the game's buttons as keys. PandaMart's own lines still say Y.

Not tested:
  - A yacht asked for while you drive: it is held at its berth until you come near.
  - Playing as Lucia. Entering a home while wanted or in a mission. An arrest with drugs on you.


FILES

  Play-PandaMart.cmd     starts the game (it runs launch.ps1).
  launch.ps1             the launcher. It reads options.ini in this folder.
  options.ini            the game folder, the saves and cache folders, DLSS, frame rate, output size, add-ons.
  pandamart.ini          PandaMart's numbers (prices, takings, drug prices, wages, bribes, times). Delete it to go
                         back to PandaMart's own numbers.
  bin\                   vodka.exe with PandaMart, build.txt, catalog\ (the photos), shader-replace\ and D3D12\.
  logs\                  play.log, and game.pid while the game runs (made at the first start).
  LICENSE-GPL-3.0.txt    the GPL version 3, the licence of the program as a whole.
  LICENSE-VODKA.txt      VODKA's licence (the GPL version 3), as in VODKA's source.
  licenses\              the licences of the code inside vodka.exe that is not VODKA's own.
  LICENSE-PandaMart-MIT.txt, NOTICE.txt   PandaMart's licence and the credits.
