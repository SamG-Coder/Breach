# 05. The office games: the desk and the meeting

The day half of Breach, ready to build. The desk trains the eye (which promise was broken?), the meeting trains
the hand (when do I press?). At night the same two questions decide the raid.

Names, nights and story beats follow [`docs/DESIGN.md`](../DESIGN.md). Where the two disagree, that file wins.

Marks: **[1]** is the one article that could be read for this, see Sources. **(own)** is my own knowledge
or judgement and was not looked up.

## 1. Why checking papers can be fun

- **Compare, don't read.** The pleasure is two papers that can't both be true. *Papers, Please*, *Ace
  Attorney* and *Orwell* all come down to laying one line against another (own).
- **Short.** A case has 70 to 100 words, which is 20 to 30 seconds of careful reading (own). The rest is
  thinking.
- **Three to five clauses, one new idea a day.** *Papers, Please* kept rule changes off days with rival
  dialogue, because in testing they went unread [1]. Ours arrive in silence: a new tool lies on the desk,
  a new line stands on the tear-off calendar, and nobody talks until one of them has been touched.
- **Light pressure.** Speed pulling against care is what makes checking exciting [1]. *Strange Horticulture*
  does without any clock (own). Here time may cost a bonus, never the answer.
- **Feedback within half a second, with a reason.** Stamp, thud, and the deciding words light up. A wrong
  stamp says why *that* clause was kept. *Obra Dinn* confirms fates in threes to discourage guessing (own);
  at 40 seconds a case, instant truth teaches more.
- **Fair means printed.** One defensible answer, every clause accounted for, the trap disproved in print.
- **The paper keeps a straight face.** *Severance* and *The Stanley Parable* work because the institution
  never winks (own). So a contract never jokes, and a letter doesn't know that it does. Lines that explain
  little leave the player something to do [1]. "Offices are awful" is worn out as a joke (own view): almost
  all our writers like the person they are reporting.

## 2. The desk game

**On the desk.** Contract left, letter right, a red BREACH stamp. A mug of Dom's terrible coffee is the clock:
steaming for 30 seconds, warm until 50, then cold. Nothing ever times out.

**One verb.** Stamp the clause that was broken, or, from Tuesday, stamp the whole contract KEPT.

| | Choose | Stamp | Underline (from Wednesday) |
|---|---|---|---|
| Mouse | point at a clause | drag the stamp there, or click twice | click a sentence |
| Keys | 1 to 5, 0 for KEPT | Enter | Tab, Space |
| Touch | tap | tap again, or drag | tap a sentence |
| Gamepad | D-pad | the button that calls a breach in the raid | right stick, X |

**Won.** The stamp lands like a heavy blow: 60 ms of stillness, red ink, the proof lights up, a colleague
has a view.

**Lost.** The first wrong stamp bounces off, that clause says why it was kept, and the coffee cools a step.
After the second, Dom solves it aloud. That costs a little pay, and the case returns in free play, reworded. After 60
seconds Nell slides a ruler under the deciding sentence. There is no game over.

**Three seals per case:** right first time, coffee still steaming, proof underlined before stamping.

| Day | New on the desk | The question | The same trick at night |
|---|---|---|---|
| Mon | three clauses | What was promised? | The Toll Keeper "shall strike no one before the bell". Make him. |
| Tue | numbers, green stamp | How many, by when? | Dogear*: "Three folds, then I lie flat." Bait the fourth. |
| Wed | exceptions, marker | What does the word mean here? | The Lamplighter spares "one who carries a light". What counts as a light? |
| Thu | clauses that overrule others | Who is bound, and is it in force? | The Registrar*: "In opening hours I lose nothing." Ring the closing bell. |
| Fri | five clauses, omissions | What is missing? | "This oath ends when", and there the page is torn. |

\* These two oaths are proposals.

**For the night.** Knowledge, not power: a bad day must never lose a raid. Right clause: one harmless clause
of tonight's oath is greyed out. Proof: the boss's tell glows once. Steaming coffee: pay. From Tuesday Nell
covers for you if you ask, without seals or penalty. In the raid the oath hangs in the same layout and is called
with the same button. Only the stamp is ten metres wide.

**Making more.** A case is a handful of fields. Blanks can be filled at random from the rules in force and
tested by the thousand, as *Papers, Please* did with its travellers [1].

## 3. Sixteen cases

### How to read them

Every case has the same fields in the same order, so a small parser can read this file as it is. Only 4b is a scene and
has its own.

- **Proof** and **Decoy** stand in the letter word for word. The proof lights up when the case is solved, and
  Nell puts her ruler under it. Where two proofs are given, underlining either sentence counts.
- **Wrong** is what the player reads when the stamp bounces off. It never names the answer.
- The mottos are printed on the tear-off calendar. They are the whole tutorial.

### Who comments

| Name | Who | On a case |
|---|---|---|
| Dom | team lead | Tired and decent. Apologises with paperwork. |
| Nell | the next desk | Doesn't say it, sticks it on. Her lines arrive as sticky notes and read like telegrams. |
| Tam | intern, snack trolley | Fast. The next sentence starts before the last one has ended. |
| Halvard | evening caretaker | Says little and means it. |
| Gwen | Accounts | Loves her charts. Holds the meeting in section 4. |
| Osman | Claims | Rings everybody. Worries about water. |
| Bea | Legal | Reads small print for pleasure. |

The first four are from `DESIGN.md`. Gwen, Osman and Bea already have bodies in `people/office.rs`; their voices are my
proposal.

### Where the cases go

| Stretch | Cases | |
|---|---|---|
| `mon_day` | 1, 2, 3 | |
| `tue_day` | 4, 5, 6 | |
| `wed_day` | 8, 9, then 4b | A museum at night suits the torch, a dripping umbrella suits the storm, and 4b is the notice that comes back |
| `thu_day` | 12, 10 | In this order, so that KEPT doesn't come twice running after 4b |
| `fri_day` | 13, 14, 15 | Then *Lindqvist v. Tallowgate*, which belongs to the story and is not written here |
| `free` | 16, then 7, 11 | and whatever was missed, reworded |

### Monday: what was promised?

Calendar: *A complaint is not a clause.*
On the desk: the red stamp, and nothing else.

#### 1. The Chess Evening

*House-sitting agreement, two weeks. Owner: Mrs. Abara. Sitter: Colm.*

1. The sitter waters the plants every day.
2. The sitter feeds the cat two meals a day.
3. The sitter lets nobody else into the house.

> The plants had water every day. The cat had his two meals a day and still grew a second chin. But there's a
> card on my table: "Lovely evening in your living room! The Chess Club." The cat has signed it. I'm not angry.
> I'd have liked to be asked.
>
> *Mrs. Abara*

- **Answer:** clause 3
- **Why:** A whole chess club spent an evening in the living room.
- **Trap:** The second chin. The cat got exactly the two meals that were agreed.
- **Proof:** `Lovely evening in your living room`
- **Decoy:** `grew a second chin`
- **Wrong 1:** They had water every day. Ask the plants.
- **Wrong 2:** Two meals a day, as agreed. The chin is his own work.
- **Reaction:** Dom: "Breach, I'm afraid. And tell the cat that his signature isn't binding."

#### 2. The Scarecrow Who Listened

*Hire of one scarecrow (human, experienced). Farmer: Hanne. Scarecrow: Mr. Pell.*

1. The scarecrow stands in the field from sunrise to sunset.
2. The scarecrow never speaks to people.
3. The scarecrow wears the hat he is given.

> He stood out there from sunrise to sunset every day, in the hat I gave him. But I hired him against
> crows, and now I have forty more of them! They sit in rows and he reads to them. And when the postwoman
> came by, he asked about her knee. It's better, she says.
>
> *Hanne*

- **Answer:** clause 2
- **Why:** He asked the postwoman about her knee, and the postwoman is a person.
- **Trap:** The crows. No clause says that they have to leave, and reading to crows isn't speaking to people.
- **Proof:** `he asked about her knee`
- **Decoy:** `now I have forty more of them`
- **Wrong 1:** Sunrise to sunset, every day. Nobody has ever stood better.
- **Wrong 3:** He wore the hat he was given. It suits him, apparently.
- **Reaction:** Nell: "Forty crows: not a breach. Forty crows: a book club."

#### 3. Good Evening, Reception

*Parrot hotel, two weeks, one parrot. Signed for him by his owner, Mrs. Tamm.*

1. The parrot comes home knowing no new words.
2. The hotel gives the parrot a warm room.
3. The hotel feeds the parrot only fruit and seeds.

> His room was warm, and the food diary is spotless: fruit, seeds, fruit, seeds. But every morning at six
> my parrot now says, "Reception, good evening. One toast, extra butter." He never said that before. I've
> started bringing him the toast. It seemed rude not to.
>
> *Mrs. Tamm*

- **Answer:** clause 1
- **Why:** "Reception, good evening" is new. He never said it before the hotel.
- **Trap:** The toast. He only asks for it. What the hotel gave him was fruit and seeds.
- **Proof:** `He never said that before` or `my parrot now says`
- **Decoy:** `One toast, extra butter`
- **Wrong 2:** The room was warm. If it hadn't been, he would say so.
- **Wrong 3:** Fruit, seeds, fruit, seeds. Talking about toast isn't eating it.
- **Reaction:** Osman: "I've rung that parrot. He put me on hold."

### Tuesday: how many, by when?

Calendar: *Count again. Then ask what is being counted.*
On the desk: the green stamp, KEPT, with a note from Halvard: "Behind the radiator. Hardly used."

#### 4. Thirteen on the Ferry

*Harbour licence. The town and Captain Moss.*

1. The ferry carries at most twelve passengers.
2. The ferry leaves exactly on the hour.
3. The captain wears the cap during every crossing.

> I counted thirteen people on board: twelve passengers and the captain, with his cap on. We left at 14:04,
> because a man was running along the pier with a birthday cake. The captain asked for a show of hands. It
> was unanimous. Please be kind. It was a very good cake.
>
> *A passenger*

- **Answer:** clause 2
- **Why:** 14:04 isn't on the hour, not even for cake.
- **Trap:** Thirteen people. Twelve of them were passengers, and the thirteenth was the captain.
- **Proof:** `We left at 14:04`
- **Decoy:** `thirteen people on board`
- **Wrong 1:** Twelve passengers. The captain isn't one of them. He works there.
- **Wrong 3:** The cap was on. The passenger noticed it specially.
- **Wrong KEPT:** Something was broken here, however nicely. Read it again with a watch in your hand.
- **Reaction:** Dom: "Breach, by four minutes. Add a note that we would have raised our hands too."

#### 5. One Spare Arm

*Order for one snowman. Sculptor: Mr. Lund. Customer: the Okafor family.*

1. The snowman is delivered by noon on Friday.
2. On delivery the snowman is at least two metres tall.
3. The sculptor brings a hat and a carrot.
4. The snowman has exactly two arms.

> He came on Friday at 11:40, two metres ten, with a hat, a carrot and three arms. One was a spare, said the
> sculptor. But by Sunday he was a puddle in a hat! We all have weekends like that, but I ordered two metres.
> My daughter would like to keep the spare.
>
> *Mrs. Okafor*

- **Answer:** clause 4
- **Why:** Three arms are not exactly two, spare or not.
- **Trap:** The puddle, which is what she complains about. The two metres only count on delivery, and on Friday he had them.
- **Proof:** `a carrot and three arms` or `One was a spare`
- **Decoy:** `he was a puddle in a hat`
- **Wrong 1:** Friday, 11:40. That is before noon.
- **Wrong 2:** Two metres ten on delivery. What the sun did later isn't in the contract.
- **Wrong 3:** Hat and carrot, both there. The hat outlived him.
- **Wrong KEPT:** Count him again, from the top down.
- **Reaction:** Gwen: "A spare arm is a breach? I'd have charged extra."

#### 6. The Ninth Voice

*House agreement. The attic choir and the neighbours.*

1. The choir rehearses on at most two evenings a week.
2. Every rehearsal ends by 21:00.
3. At most eight choir members sing at once.
4. The windows stay shut while the choir sings.

> They sang on Monday and Thursday, windows shut, and finished at 20:58 both times. I sit underneath with my
> tea and count the voices. On Monday there were eight. On Thursday there were nine! I should add that the
> ninth was me. I know the alto part now. Please don't stop them.
>
> *The neighbour below*

- **Answer:** KEPT
- **Why:** Eight choir members sang. The ninth voice came from the flat below.
- **Trap:** Nine voices. Clause 3 counts choir members, not voices.
- **Proof:** `the ninth was me`
- **Decoy:** `On Thursday there were nine!`
- **Wrong 1:** Monday and Thursday make two evenings.
- **Wrong 2:** 20:58, both times. That leaves two minutes for coats.
- **Wrong 3:** Count the members, not the voices. Where was the ninth one sitting?
- **Wrong 4:** The windows were shut. It comes through the ceiling.
- **Reaction:** Nell: "No breach. Choir had a vacancy. Filled."

### Wednesday: what does the word mean here?

Calendar: *A clause that only explains a word can't be broken.*
On the desk: a torch, and a yellow marker with a note from Bea: "Show me where." The power is out and the coffee was
cold to begin with, so there is no clock today and no seal for speed.

#### 7. The Duck Is for Morale

*Lease, second floor left. Landlady: Mrs. Quist. Tenant: Mr. Amadi.*

1. The tenant keeps no animals in the flat.
2. Fish do not count as animals in this contract.
3. The tenant pays the rent on the first of the month.
4. The tenant leaves the walls white.

> I only came up about the tap. The rent's always there on the first and the walls are still white. But there
> are eleven carp in his bath! Fish don't count, I know. I counted them anyway, while a live duck looked on. He
> says the duck is for morale.
>
> *Mrs. Quist*

- **Answer:** clause 1
- **Why:** A duck is an animal, and clause 2 only excuses fish.
- **Trap:** The eleven carp. Under clause 2 they don't count.
- **Proof:** `a live duck looked on` or `the duck is for morale`
- **Decoy:** `eleven carp in his bath`
- **Wrong 2:** Clause 2 asks for nothing. It only says what "animals" means here.
- **Wrong 3:** The rent is always there on the first.
- **Wrong 4:** The walls are still white. Damp, probably, but white.
- **Wrong KEPT:** Go through that bath again, one guest at a time.
- **Reaction:** Osman: "Eleven carp and a duck, on the second floor. Has anybody warned the first?"

#### 8. The Guard Reports Himself

*Night duty, town museum. Guard: Emil.*

1. The guard walks a round every hour.
2. The guard stays awake on duty.
3. The guard touches no exhibits.
4. Exhibits with a blue dot may be touched.

> I'd like to report myself. At three I sat on the throne. That's allowed, it has a blue dot, I checked
> twice. I stayed awake and walked every round. But the knight's helmet had slipped and he looked so tired,
> so I put it straight. The knight has no dot. He looks better now.
>
> *Emil, night guard*

- **Answer:** clause 3
- **Why:** He touched the knight's helmet, and the knight has no blue dot.
- **Trap:** The throne. It has its dot, so sitting on it was allowed.
- **Proof:** `so I put it straight` or `The knight has no dot`
- **Decoy:** `I sat on the throne`
- **Wrong 1:** He walked every round.
- **Wrong 2:** He was awake. People who are asleep rarely file reports.
- **Wrong 4:** Clause 4 only gives permission. Permission can't be broken.
- **Wrong KEPT:** He reported himself for a reason. Look for the dot.
- **Reaction:** Dom: "Breach, sorry to say. Send him the form, and a sheet of blue dots."

#### 9. Ten Days, Two of Them Wet

*Loan slip, the umbrella library. Borrower: Anselm.*

1. The borrower returns the umbrella within three days.
2. Days without rain do not count.
3. The borrower lends the umbrella to nobody.
4. The umbrella comes back dry.

> I've had your umbrella for ten days, but it only rained on two of them, and today is one of the two. I
> lent it to nobody, though people asked. I brought it back through the downpour, closed, to spare it. It's
> now dripping on your counter. So am I.
>
> *Anselm*

- **Answer:** clause 4
- **Why:** An umbrella that is dripping on the counter isn't dry.
- **Trap:** Ten days. Eight of them were dry and don't count, which leaves two.
- **Proof:** `dripping on your counter` or `through the downpour, closed`
- **Decoy:** `your umbrella for ten days`
- **Wrong 1:** Only rainy days count. That makes two, and he had three.
- **Wrong 2:** Clause 2 only explains how to count. Nobody can break it.
- **Wrong 3:** He lent it to nobody, though people asked.
- **Wrong KEPT:** Would you put that umbrella back on the shelf as it is?
- **Reaction:** Tam: "He got soaked so the umbrella wouldn't, which it did, and honestly? I want to meet him."

#### 4b. Page Two

The notice that comes back, for `wed_day`: you stamped it, it was right by everything you had been given, and somebody
is paying for it.

*Harbour licence, page two. The town and Captain Moss.*

4. The ferry may wait up to five minutes for anybody who is running.
5. A breach costs the captain a week's pay.

> You weren't wrong. You had page one. Page two was stuck to the envelope, with jam, I'm afraid. I'm home for a week
> without pay, and I've already painted the railing. Twice. The cake was for a six-year-old, by the way. Could somebody
> look at clause 4? I miss the boat.
>
> *Captain Moss*

- **Answer:** KEPT
- **Why:** The man on the pier was running, and 14:04 is only four minutes.
- **By hand:** Both pages and yesterday's letter lie side by side. Draw the pen through your own red stamp, one long stroke,
  then set KEPT beside it. No seals, no coffee, no comment until it is done.
- **Reaction:** Dom: "You read everything they gave you. Next time, ask what they didn't."

That sentence is the hinge of the week. On Thursday the oath of the Avenue turns up with a torn edge, and on Friday the
missing page decides everything. The cake on Friday's desk is the captain's answer.

### Thursday: who is bound, and is it in force?

Calendar: *One clause can send another home. And ask who promised.*
On the desk: nothing new. A biscuit from Tam's trolley, with a bite in it.

#### 10. An Apology to a Cow

*Rules of the lighthouse. The harbour office and the keeper.*

1. The keeper lights the lamp at dusk.
2. The keeper makes no noise after 22:00.
3. In fog the keeper sounds the horn every ten minutes, whatever clause 2 says.
4. The keeper writes down every passing ship.

> The lamp came on at dusk, very pretty. Then, at two in the morning, the horn! Every ten minutes! And not
> one ship went by! I put on my coat to complain, but the fog was so thick that I couldn't find the
> lighthouse. I apologised to a cow. I want silence after 22:00.
>
> *The manager of the hotel next door*

- **Answer:** KEPT
- **Why:** In fog the horn has to sound, and clause 3 overrules clause 2.
- **Trap:** Noise at two in the morning. On a clear night it would be a breach.
- **Proof:** `the fog was so thick`
- **Decoy:** `at two in the morning, the horn!`
- **Wrong 1:** The lamp came on at dusk. Very pretty, even.
- **Wrong 2:** Read the clause below it, then look out of the window.
- **Wrong 3:** Every ten minutes, exactly as written.
- **Wrong 4:** No ship went by, so there was nothing to write down.
- **Reaction:** Dom: "No breach. Somebody should write to the cow, though. I'll do it."

#### 11. Jonah's Pudding

*Fridge agreement, flat 3. Signed by everybody who lives there.*

1. Whoever empties a bowl washes it the same day.
2. Food belongs to the person whose name is on it.
3. Nobody eats food that belongs to somebody else.
4. Once its date has passed, food belongs to everybody.

> Yes, I ate the whole pudding. Yes, it said JONAH on it, twice, with a drawing of him looking stern. But its
> date was Monday and I ate it on Wednesday. I know my clauses. It's Saturday now and the bowl is still in
> the sink, unwashed. I was saving that part for Jonah.
>
> *Jonah's flatmate*

- **Answer:** clause 1
- **Why:** Emptied on Wednesday, and still unwashed on Saturday.
- **Trap:** The name. After Monday the pudding belonged to everybody, stern drawing or not.
- **Proof:** `still in the sink, unwashed`
- **Decoy:** `it said JONAH on it, twice`
- **Wrong 2:** Clause 2 only says whose food is whose. It asks for nothing.
- **Wrong 3:** Whose pudding was it on Wednesday? Look at the date.
- **Wrong 4:** Clause 4 isn't being broken here. It's being enjoyed.
- **Wrong KEPT:** Somebody who says "I know my clauses" hasn't said "all of them".
- **Reaction:** Tam: "Why is everyone looking at me? This one had no name on it."

#### 12. He Does That With Brides

*Dog-walking agreement. Owner: Ms. Duarte. Walker: Finn. Dog: Professor.*

1. The walker keeps the dog on the lead at all times.
2. The owner tells the walker beforehand about the dog's habits.
3. The walker gives the dog one biscuit per walk.
4. If it thunders, the walker brings the dog straight home.

> I'm so sorry. He was on the lead the whole time, which is how we both got into the wedding photographs.
> One biscuit, no thunder. When I told the owner, she laughed: "Oh, he always does that with brides! I meant
> to mention it." I've ordered a print. We look happy.
>
> *Finn*

- **Answer:** clause 2
- **Why:** The owner never mentioned the brides. That was her promise, not his.
- **Trap:** The apology. Finn is sorry, but he kept every clause that was his to keep.
- **Proof:** `I meant to mention it` or `he always does that with brides`
- **Decoy:** `I'm so sorry`
- **Wrong 1:** The dog was on the lead the whole time. So was Finn.
- **Wrong 3:** One biscuit, as agreed.
- **Wrong 4:** No thunder. At most an organ.
- **Wrong KEPT:** Finn kept all his promises. He wasn't the only one who made any.
- **Reaction:** Dom: "Remember this one. The person who says sorry isn't always the one who owes it."

### Friday: what is missing?

Calendar: *Look for what isn't there.*
On the desk: a slice of birthday cake, with the compliments of Captain Moss. The clock on the wall says 17:05, and it
only moves when you stamp: 17:20, 17:35, 17:50. It looks like a race and can't be lost.

#### 13. He Borrowed Three Things

*Engagement of one magician for one birthday. Signed by the host.*

1. The show lasts one full hour.
2. No live animals take part.
3. The magician gives away no secrets.
4. The host provides a small table.
5. Whatever the magician borrows, he returns before he leaves.

> A full hour, my little table, not one secret, and the dove was only a glove. For the finale he borrowed a
> watch, a ring and my husband. How we gasped! Then he gave back the watch and the ring, bowed and drove away.
> Lovely evening. If you see my husband, dinner's at seven.
>
> *The host*

- **Answer:** clause 5
- **Why:** Three things borrowed, two returned. The husband is still out.
- **Trap:** The dove. It was a glove, and gloves aren't alive.
- **Proof:** `he gave back the watch and the ring` or `a watch, a ring and my husband`
- **Decoy:** `the dove was only a glove`
- **Wrong 1:** A full hour, and worth every minute.
- **Wrong 2:** No live animals. The dove was a glove.
- **Wrong 3:** Not one secret got out. We would rather like to know one.
- **Wrong 4:** The little table was there.
- **Wrong KEPT:** Make two lists: what he took, and what came back.
- **Reaction:** Nell: "Check the glove."

#### 14. The Last Night of May

*Flat-share contract, fourth floor right. New tenant: Bo.*

1. This contract begins on the first of June.
2. The tenant plays no drums in the flat.
3. The tenant has at most two guests at a time.
4. The tenant feeds no pigeons.
5. The tenant waters the fern every Sunday.

> On the last night of May there were drums, forty guests, and every pigeon in town, dining on his balcony!
> At midnight it stopped. Since then: no drums, no guests, no crumbs, and each Sunday he waters the fern.
> It's been three weeks. The pigeons still come and wait. So do I, a little.
>
> *The neighbour across the landing*

- **Answer:** KEPT
- **Why:** The party ended with May, and the contract only began with June.
- **Trap:** Drums, guests and pigeons. Three clauses at once, all of them one night too early to break.
- **Proof:** `On the last night of May` or `At midnight it stopped`
- **Decoy:** `drums, forty guests, and every pigeon in town`
- **Wrong 1:** Clause 1 only says when it all begins. It may be worth a second look.
- **Wrong 2:** There were drums. When were there drums?
- **Wrong 3:** Forty is more than two. Now look at the date.
- **Wrong 4:** The pigeons were fed. Ask them when.
- **Wrong 5:** Every Sunday. The fern has never been better.
- **Reaction:** Bea: "He read clause 1 and planned the party around it. I'm having this framed."

#### 15. Private, for Edith

*Time capsule, town square. The town and its mayor.*

1. The capsule is opened after exactly fifty years.
2. Nothing is added to it before then.
3. The mayor reads every letter aloud.
4. Letters marked "private" go unread to the person named.
5. Everything else goes to the museum.

> Fifty years to the day, nothing added. The mayor read out all forty letters and skipped one shopping list.
> It's in the museum now with the rest. One letter said "private, for Edith". He had begun before he noticed,
> and we were crying too hard to stop him. Edith is 71. She said yes.
>
> *The town clerk*

- **Answer:** clause 4
- **Why:** Edith's letter was private, and the mayor read it to the whole square.
- **Trap:** The shopping list he skipped. Clause 3 is about letters, and a list isn't one.
- **Proof:** `private, for Edith` or `He had begun before he noticed`
- **Decoy:** `skipped one shopping list`
- **Wrong 1:** Fifty years to the day.
- **Wrong 2:** Nothing was added.
- **Wrong 3:** He read every letter. If anything, he was too thorough.
- **Wrong 5:** The rest is in the museum, shopping list included.
- **Wrong KEPT:** A whole square heard something that was meant for one person.
- **Reaction:** Dom: "Breach. I'll sign the notice. And then the card."

### After the story: the special

Calendar: a blank page.
On the desk: evening, next Monday. Everybody has gone home except Halvard. One envelope, no stamp, still warm. The
steam over the mug stands still, so there is no clock for this one either.

#### 16. Are You There?

*No file number. Burnt into the paper by hand: the oath of the Keeper of the Last Door.*

1. I stand at my door by day and by night.
2. I strike no one who has laid down their weapon.
3. I answer every question with the truth.
4. I open to anyone who knocks three times.
5. If I break my word, my armour breaks with it.

> It stood at its door, as always. We laid down our weapons and it struck nobody. Our healer knocked twice,
> then lost her nerve, and the door stayed shut. So I asked it, "Are you there?" It thought for a very long
> time. Then it said, "No." And we heard a buckle snap.
>
> *Unsigned*

- **Answer:** clause 3
- **Why:** It answered, so it was there. "No" was a lie.
- **Trap:** The shut door. The healer knocked twice, and clause 4 asks for three.
- **Proof:** `Then it said, "No."` or `"Are you there?"`
- **Decoy:** `the door stayed shut`
- **Wrong 1:** It stood at its door, as always.
- **Wrong 2:** They laid down their weapons, and it struck nobody.
- **Wrong 4:** Count the knocks.
- **Wrong 5:** Clause 5 only says what a breach costs. And something did snap.
- **Wrong KEPT:** Then why did the buckle snap?
- **Reaction:** Halvard: "That one wasn't there when I did the lights."

What it is for: `DESIGN.md` has six Signatories, and one of them nobody has met. This is the first trace of that one, a
paper from the other side about somebody who says they aren't there. If the special is wanted inside the week, it can lie
on the desk on Thursday evening, before the Archive.

It also hands the raid a weapon: a question. The Keeper learns, so "Are you there?" works only once. But it never says
anything except yes or no, and for that there is a question that always works: **"Will you answer this with no?"** Yes
would be a lie, no would be a lie, and silence breaks the clause as well. One buckle for each.

### Three ideas the cases hand to the raid

- **Clauses that explain or permit can't be broken** (cases 7 to 9, 11, 14, 16). In an oath they are the bait.
  A call on one of them bounces off like the stamp does.
- **The one who apologises isn't always the one who owes** (case 12). In a raid with two bosses, ask which of
  them swore.
- **KEPT is a real answer** (cases 6, 10, 14, and 4b). One boss should be honest, the Weigher for instance. The right
  call is KEPT, and it deserves a bow, a fair duel and the better reward.

### Answer key

Words are contract and letter together, without title and signature. Reading time is at 3.5 words a second.

| # | Day | Title | Clauses | Words | Reading | Answer | What the trap plays on |
|---|---|---|---|---|---|---|---|
| 1 | Mon | The Chess Evening | 3 | 74 | 21 s | 3 | a result is not a promise |
| 2 | Mon | The Scarecrow Who Listened | 3 | 78 | 22 s | 2 | the loudest complaint is in no clause |
| 3 | Mon | Good Evening, Reception | 3 | 71 | 20 s | 1 | a word is not a meal |
| 4 | Tue | Thirteen on the Ferry | 3 | 73 | 21 s | 2 | who is being counted |
| 5 | Tue | One Spare Arm | 4 | 85 | 24 s | 4 | when it is measured |
| 6 | Tue | The Ninth Voice | 4 | 83 | 24 s | KEPT | what is being counted |
| 7 | Wed | The Duck Is for Morale | 4 | 84 | 24 s | 1 | an exception |
| 8 | Wed | The Guard Reports Himself | 4 | 80 | 23 s | 3 | a permission |
| 9 | Wed | Ten Days, Two of Them Wet | 4 | 76 | 22 s | 4 | a rule for counting |
| 10 | Thu | An Apology to a Cow | 4 | 89 | 25 s | KEPT | one clause overrules another |
| 11 | Thu | Jonah's Pudding | 4 | 90 | 26 s | 1 | a right that has expired |
| 12 | Thu | He Does That With Brides | 4 | 91 | 26 s | 2 | an apology is not a breach |
| 13 | Fri | He Borrowed Three Things | 5 | 86 | 25 s | 5 | something odd, fully explained |
| 14 | Fri | The Last Night of May | 5 | 92 | 26 s | KEPT | the contract hadn't begun |
| 15 | Fri | Private, for Edith | 5 | 90 | 26 s | 4 | a list is not a letter |
| 16 | Special | Are You There? | 5 | 98 | 28 s | 3 | a condition that wasn't met |

Answers: clause 1 three times, clause 2 three times, clause 3 three times, clause 4 three times, clause 5
once, KEPT three times. No answer comes twice in a row, neither in this order nor in the story's, and KEPT is
once the last, once the first and once the middle case of its day.

## 4. The meeting: "The Nod"

Everything here is my own design, except the numbers from the code in 4.2.

### 4.1 The idea

Gwen from Accounts presents, and everybody nods. You have one button. Nod so that your chin goes down as her pointer
hits the board, and never nod at an offer, because in this building a nod counts as a signature. It takes 45 to 60
seconds.

The story has one meeting, on Tuesday. Its running order is the first one in 4.8. The five days in 4.5 are the full
course, for free play, or for a version in which there is a meeting every day.

The camera stands where it stands in a raid when you have locked on: Gwen in the middle, the back of your own head at
the edge of the picture. Picture, sound and finger are the same as at night. Only the sword is a pointer.

The button is the raid's guard: right mouse, LT, the shield on a phone. Space, A and a tap anywhere do it too, but the
prompt shows the guard.

What it borrows (own knowledge): from *Rhythm Heaven*, a cue one could follow with closed eyes, and a miss that is as
funny as a hit. From *WarioWare*, a rule that fits into one word. From the *Yakuza* games, that everybody in the room
means it.

### 4.2 What the fights give us

Read from the code that Breach has taken over from Otherwake. The parry stands there as a bare number. Make it a
constant first, so that both games take it from one place. If a discipline has a wider parry, the meeting still uses
the plain one.

| In the fight | Value | Where |
|---|---|---|
| Parry | the guard goes up at most 0.19 s before the blow lands. Earlier it is a plain block, later the blow has landed | `hero.rs`, `hurt_hero` |
| Glint | on the tip of the weapon, always about 0.27 s before the blow lands. Gold can be parried, red can't | `foe.rs`, `strike` and `warn` |
| Speed | the bosses' cuts, sweeps and overhead blows land 0.73 to 0.83 s after the first movement, those of lesser enemies after 0.53 to 0.62 s | worked out from `foe.rs`, `data.rs` and `anim.rs` |
| Two-hit chain | the second blow lands about 0.59 s after the first | the same |
| The swing | back, then still for a moment, then all at once | `foe.rs`, `swing_at` |

### 4.3 One line, moment by moment

T is the moment when the pointer hits the board.

| When | You see | You hear |
|---|---|---|
| 3 to 4 s before T | the whole sentence at once. A highlight runs along it as she speaks | Gwen's mumble, one soft blip per syllable. No words, so nothing to record or translate |
| the backswing | the pointer goes back and then stands still, on the same curve as a sword | only the wall clock |
| T - 0.27 s | a glint at the tip | the raid's glint, quietly |
| T | it hits the board on the last word | *tock*, together with a tick of the clock |
| T + 0.05 s | one word beside your head: how it was | a chime, a rustle or a cough |

Two rules keep it fair. The sentence has at most ten words and stands there long before the glint, so nobody has
to decide and press in the same moment. And the glint comes 0.27 s before the tap, every day, like at night.
Everything else may change. The glint may not.

### 4.4 The windows

Seconds before (-) and after (+) the tap.

| Day | Backswing to tap | Polite | On the dot | A touch late |
|---|---|---|---|---|
| Mon | 1.20 | -0.45 to -0.19 | -0.19 to 0 | 0 to +0.12 |
| Tue | 1.05 | -0.40 to -0.19 | -0.19 to 0 | 0 to +0.10 |
| Wed | 0.95 | -0.35 to -0.19 | -0.19 to 0 | 0 to +0.08 |
| Thu | 0.85 | -0.31 to -0.19 | -0.19 to 0 | 0 to +0.06 |
| Fri | 0.75 | -0.27 to -0.19 | -0.19 to 0 | 0 to +0.04 |

- **The middle never changes. It is the parry.** Only the forgiveness around it shrinks. On Friday the arm is as
  fast as a boss's, and a nod only counts once the tip has flashed.
- **Early is always kinder than late**, because at night early is a block and late is a hit. So the meeting raises people
  who press early, and the story lives on that. "You nod early," says Dom on Tuesday, and he is right even about a
  perfect nod. That night Kind Regards says it about your parry and holds his blow. On Thursday at dawn he teaches you to
  wait for the glint.
- **Two ways lead to a good nod:** feel the beat, or answer the flash. People need about 0.2 to 0.25 s to answer
  something they see (own), and counted from the glint that ends just inside the window. Both have to work, because
  players differ.
- **One nod per tap.** The first press after the arm has begun to move is the one that counts, and then the head needs
  0.35 s to come back up. Whoever hammers the button therefore nearly always nods too early.

```rust
/// Shared by the raid and the meeting. Never write this number twice.
pub const PARRY: f32 = 0.19;

/// `d`: the moment of the press minus the moment of the tap. Early is negative.
fn judge(d: f32, offer: bool, early: f32, late: f32) -> Nod {
    if d < -early || d > late {
        Nod::Fidget
    } else if offer {
        Nod::Signed
    } else if d < -PARRY {
        Nod::Polite
    } else if d <= 0.0 {
        Nod::OnTheDot
    } else {
        Nod::Late
    }
}
```

### 4.5 The full course

Each day teaches one thing a swordsman does, and the crutches go one after the other. In the Tuesday meeting of the story
the first four steps follow each other within a minute.

| Day | Agenda | New | What still helps | Her pointer | At night |
|---|---|---|---|---|---|
| Mon | The Quarter | single taps | a ring that closes round the tip and turns gold in the last 0.19 s, a glowing tip, the wall clock | a pen | one slow blow |
| Tue | The Budget | offers: don't nod | the tip glows, a gold star for a nod, a red cross for an offer. The wall clock | a ruler | a blow that can't be parried |
| Wed | The Workshop | two taps, 0.6 s apart: nod twice | the same | a telescopic pointer | a two-hit chain |
| Thu | The Vision | the held breath: the arm goes back up to 0.6 s too soon, and waits | only the glint, now white. The wall clock has stopped | a window pole | a held blow, as Kind Regards strikes it. The arm lies, the glint doesn't |
| Fri | The Outlook | the projector dies, the room is dark, everything comes mixed | the white glint, and the words glow. Halvard has wound the clock | a curtain rail | the Lamplighter's second phase, in the dark |

**The glint never lies, it only says less.** Until Wednesday the tip glows for the whole backswing and says
*whether*, and the glint says *when*. From Thursday the glow is gone: *when* is still in the glint, but *whether* is
only in the words. The rule for the words is always the same and is printed on the agenda: *A nod counts
as a signature. If it would promise something, don't.*

Until Wednesday every offer ends in a question mark. From Thursday that no longer works: some offers are
dressed as statements, and one question is perfectly harmless.

### 4.6 Twenty-four lines to nod at

The tap falls on the words in bold. "..." is a held breath.

| Id | Line | Kind | First day |
|---|---|---|---|
| N1 | Good morning. I've brought **slides**. | single | Mon |
| N2 | This line goes up. That's **good**. | single | Mon |
| N3 | The quarter lasted three months, as **planned**. | single | Mon |
| N4 | Our customers are, above all, **customers**. | single | Mon |
| N5 | Communication is mostly **talking**. | single | Mon |
| N6 | I'll read you this slide, word for **word**. | single | Mon |
| N7 | Together we are more than one **person**. | single | Mon |
| N8 | Every journey begins with a **spreadsheet**. | single | Mon |
| N9 | This is the cost column. We call it **Colin**. | single | Tue |
| N10 | The numbers speak for themselves, but rather **quietly**. | single | Tue |
| N11 | If we all pull one rope, it gets **longer**. | single | Tue |
| N12 | We take this offline, and then back **online**. | single | Tue |
| N13 | Let me circle back to the **circle**. | single | Tue |
| N14 | Less **paper**, more **printouts**. | double | Wed |
| N15 | Think **big**, but inside the **box**. | double | Wed |
| N16 | First we **align**, then we **realign**. | double | Wed |
| N17 | Colin **grows**, and we grow with **him**. | double | Wed |
| N18 | We **listen**, and then we **present**. | double | Wed |
| N19 | I'll keep this short ... **ish**. | held | Thu |
| N20 | The heart of this company is ... the **printer**. | held | Thu |
| N21 | The winner of the quarter is ... the **quarter**. | held | Thu |
| N22 | Isn't that a lovely **chart**? | single, the harmless question | Thu |
| N23 | The projector is off, but the vision is **on**. | single | Fri |
| N24 | That's everything. Have a good **weekend**. | single, the last nod of the week | Fri |

### 4.7 Ten lines one must not nod at

| Id | Line | Dressed as | First day | If you nod |
|---|---|---|---|---|
| X1 | So you'll take the weekend **shift**? | question | Tue | "Signed." On Saturday, when you come in for the roof anyway, your name is on the rota. |
| X2 | Shall I start again from the **beginning**? | question | Tue | She does, twice as fast: five seconds more, the first two lines again, for no points. The whole table sighs, on the beat. |
| X3 | Could anyone do something about the **printer**? | question | Tue | From now on Bartleby no longer says WOULD PREFER NOT TO. He says WOULD PREFER, and then your name. |
| X4 | Shall I sing the next **slide**? | question | Wed | She sings it. The worst part is that it's rather good. |
| X5 | You have all read the handbook, haven't **you**? | question | Wed | "Wonderful! Your favourite chapter?" You hear yourself say: "The index." She writes it down. |
| X6 | Would seven in the morning suit **everyone**? | question | Wed | Tomorrow's office scene begins in the dark, and your hair isn't in yet. |
| X7 | The mascot costume still needs a **person**. | statement | Thu | It's a badger. For the first case tomorrow the stamp is held by a paw. |
| X8 | Somebody will surely take the **minutes**. | statement | Thu | You get a pen. The minutes will read: "Everybody: yes." |
| X9 | Another hour wouldn't hurt **anyone**. | statement | Fri | The clock on the wall goes back one hour. Only the clock. You feel it in your knees. |
| X10 | Whoever nods now organises the summer **party**. | statement | Fri | On Monday there is a single balloon on your desk. It has your name on it. |

A wrong nod costs two points and a little dignity, and nothing else. The prank is the punishment, and it should be
funny enough that people nod on purpose the second time.

### 4.8 Running orders

The number is the second on which the tap falls. Doubles tap again 0.6 s later. In held lines the arm goes back 0.35
to 0.6 s early, and the glint and the tap come when they always do. New lines get five seconds, old
ones four, or five after a double. Repeats are deliberate: a phrase that comes back is quicker to read and funnier
to hear.

- **The story's meeting, 60 s:** 5 N1, 10 N2, 15 N9, 20 X1, 25 N14, 30 N17, 36 N20, 41 X3, 46 N19, 51 N24, 56 X2.
  Tuesday's windows. The ring helps for the first three lines and comes back after two misses. The tip glows until the
  end.
- **Mon, 47 s:** 6 N1, 11 N2, 16 N3, 21 N4, 26 N5, 31 N6, 36 N7, 41 N8
- **Tue, 53 s:** 5 N9, 10 N10, 14 N2, 19 X1, 24 N11, 29 N12, 34 X3, 38 N5, 43 N13, 48 X2
- **Wed, 59 s:** 5 N14, 10 N11, 15 X4, 20 N15, 25 N16, 30 X6, 35 N17, 40 N10, 45 X5, 49 N7, 54 N18
- **Thu, 56 s:** 5 N19, 9 N8, 14 N20, 18 X3, 23 N17, 28 X7, 33 N22, 37 N13, 42 X8, 46 N5, 51 N21
- **Fri, 58 s:** 5 N23, 9 N22, 14 X9, 18 N16, 23 N21, 27 X1, 31 N2, 35 N17, 40 N20, 44 N10, 49 X10, 54 N24

Some of the order is the joke. In the story's meeting the printer is named the heart of the company, and the next line
asks who will do something about it. Then she wishes everybody a good weekend, everybody nods, and Dom says quietly:
"It's Tuesday." And when it is over at last, she asks whether she should start again. In the full course the best moment is
Friday's second line: in total darkness she asks whether that isn't a lovely chart. It is safe to nod. Nobody can prove
otherwise.

### 4.9 What comes back

| When | What is shown or said |
|---|---|
| on the dot | "On the dot." / "Textbook." / "Decisive." |
| polite | "Polite." / "Eager." |
| a touch late | "A touch late." |
| missed | "You were with the plant." / "You were elsewhere." |
| an offer left alone | "Well sat." / "Nobody saw you." / for X1 only: "Not your Saturday." |
| an offer nodded at | "Signed." and the sticky note lands on your forehead |
| five in a row | Tam rolls a biscuit across the table |
| ten in a row | Gwen: "You understand charts." |
| three fidgets | Gwen: "A question at the back? No? Wonderful." |
| four misses in a row | You fall asleep. Your forehead hits the table exactly on the beat. Gwen: "Thank you! That's the spirit." The meeting ends early |

**The minutes**, one line at the end:

- 95 % and more: "Decisions reached: none. Posture: excellent."
- 80 %: "Decisions reached: none. You looked interested."
- 60 %: "Decisions reached: none. You were there."
- less: "Decisions reached: none. You were there in spirit."
- asleep: "Decisions reached: one. You agreed to it with your forehead."

After the minutes, whatever they say, Dom: "You nod early."

**Things that go on meanwhile.** The first two are clues, and nobody ever points at them:

- **Dom nods too, always exactly on the dot, without looking up from his mail.** Whoever notices can learn the beat from
  him. It is the timing of the most feared duellist in BREACH, in plain sight, half a day before one meets him.
- **Nell takes notes.** If the camera ever passes her pad, it shows a knight whose shield is a door.
- Gwen's pointer is telescopic, and with every slide she pulls it out a little further. In the end it is as long as a
  spear and she holds it in the raid's own guard pose. In the full course it grows from day to day, from a pen to a
  curtain rail.
- Colin, the cost column, is one bar on the chart. He is taller every time, and in the end he leaves the paper.
- Tam builds a tower of sugar cubes, one for every good nod. It falls when you miss.
- In the dark meeting of the full course Halvard comes in with a bulb, sees everybody nodding at nothing, and nods too.

### 4.10 Points and the night

On the dot 2, polite 1, a touch late 1, an offer left alone 2, everything else 0. A double counts as two nods. An offer
is only left alone if the button wasn't touched, so fidgeting through it earns nothing.

The share of what was possible gives **steady hands** for the night: one at 60 %, two at 80 %, three at 95 %. A steady
hand widens one parry from 0.19 to 0.25 s, and is only used up when it was needed, so it is never wasted on a
parry that would have worked anyway. The raid has to be winnable without any.

I set these steps by feel and then checked them with a simulation of the running orders, 4,000 meetings for every
number. The players in it are assumptions, not people: except for the good hand and the hammering one, they fall for
10 % of the offers in the story's meeting, and in the full course for 5 % on Tuesday and Wednesday, 15 % on Thursday and
25 % on Friday. So this shows that the rules hold together, and no more than that. Share of the points, in per cent:

| Simulated player | Story | Mon | Tue | Wed | Thu | Fri |
|---|---|---|---|---|---|---|
| hammers the button, every 0.35 to 0.8 s | 4 to 11 | 0 to 3 | 0 to 7 | 7 to 20 | 1 to 13 | 1 to 20 |
| beginner, presses scatter by 0.13 s | 74 | 71 | 77 | 72 | 69 | 64 |
| average, presses scatter by 0.08 s | 86 | 86 | 88 | 86 | 83 | 80 |
| average, but always a little late | 66 | 61 | 69 | 62 | 59 | 52 |
| watches the arm and not the glint | 76 | 88 | 90 | 89 | 64 | 71 |
| good hand, presses scatter by 0.05 s | 95 | 94 | 96 | 95 | 95 | 94 |

Two rows show the teaching at work: whoever is always late runs out of forgiveness by Thursday, and whoever watches
the arm is caught out on the day when the arm lies.

In free play the running orders are shuffled after the first week, the glint stays white, and Nell can cover here as well.

### 4.11 Fair and comfortable

- **Every beat twice**, for the eye and for the ear. The words are always written out, and an option has the browser
  read them aloud. Colour never stands alone: nodding is a round star, an offer is a cross.
- **Settings shared with the raid:** relaxed timing (all windows times 1.5), keep the ring, keep the colours, more time
  to read (1.5 s more between lines).
- **Judge by the time stamp of the press**, not by the frame in which the game notices it.
- **Sound is scheduled early** by the output delay that the browser reports. Wireless headphones can add far more than
  a parry window (own), so offer a calibration in the options: nod eight times to the wall clock.
- If most testers land late, move the clock of both games by the measured delay. Don't widen the window, or the day
  teaches the wrong moment.
- With reduced motion there is no shake and no sticky note in the face. It lands on the table.

### 4.12 What to measure

My own targets, to be corrected by the first ten testers.

| Question | Good | If not |
|---|---|---|
| Median time per case | 30 to 40 s | above 50 s, shorten the letter, not the clauses |
| Right at the first stamp | about 90 % on Monday, 65 % on Friday | |
| First stamps that fall for the trap | 15 to 25 % | above 40 % the text is unfair, below 5 % it isn't a trap |
| Testers who still disagree after reading the reason | none | reword the case, whoever is right |
| Nods on time on Monday | 6 of 8 | lengthen the backswing, leave the middle window alone |
| Offers nodded at on Friday | about one in four | |
| Parries in the first raid, with and without the meeting | clearly more with it | then it is only a joke. A good one, so make it shorter |

## Sources

**Read for this document**, through a tool that hands back a detailed summary and not the page itself:

- [1] Leigh Alexander, "Designing the bleak genius of Papers, Please", Game Developer, 2013, with Lucas Pope.
  https://www.gamedeveloper.com/design/designing-the-bleak-genius-of-i-papers-please-i-

**From the project itself**, for the numbers in 4.2, the names and the story:

- `docs/DESIGN.md` and `crates/core/src/people/office.rs` in this repository.
- Otherwake, `hero.rs`, `foe.rs` and `data.rs` in `crates/core/src/game`, and `crates/core/src/anim.rs`.
  https://github.com/SamG-Coder/otherwake

**Found by search but not opened.** The search showed titles only, so nothing above rests on these pages. Where it
showed no proper title, the one given here is read off the address. Worth reading if somebody goes on from here:

- "Papers, Please: A Modern Classic". https://ashlanderanalysis.substack.com/p/papers-please-a-modern-classic
- "Skaggs PapersPlease", GDC Game Narrative Review, 2015. https://media.gdcvault.com/gdc2015/GameNarrativeReview/Skaggs_PapersPlease.pdf
- "Discrepancy Detected. Operationalizing Immigration and Borderzone Policy in Papers, Please". https://doi.org/10.26092/elib/401
- "How Rhythm Heaven Works". https://rhythm-heaven-groove.pages.dev/how-it-works
- "Using medical stories and heart conditions to create musical challenges in Rhythm Doctor". https://gamedeveloper.com/design/using-medical-stories-and-heart-conditions-to-create-musical-challenges-in-rhythm-doctor
- "Corporate satire in games isn't funny anymore". https://www.pcgamer.com/corporate-satire-in-games-isnt-funny-anymore
- "Time Extend: The Stanley Parable". https://pcgamer.com/au/time-extend-the-stanley-parable
- "My search for interactive satire". https://gamasutra.com/design/my-search-for-interactive-satire
- "A Brilliant Indie Video Game Inspired The Creator Of Severance". https://www.slashfilm.com/1814999/severance-video-game-inspiration-the-stanley-parable
