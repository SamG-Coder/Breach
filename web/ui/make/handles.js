// What one could be called. A handle is made from what somebody has just chosen: one from the trade, one from where they come from, and
// one from whatever they have put on their head. Sixteen letters at most, as on every label in the building.

const TRADE = {
  longblade: ['PointTaken', 'LongNotice', 'CuttingRemarks', 'EdgeCase', 'LongStoryShort', 'SharpPractice'],
  twins: ['InDuplicate', 'DoubleEntry', 'PleaseInitial', 'BothCopies', 'DoubleBooked', 'SeeOverleaf'],
  gavel: ['MotionCarried', 'OrderOrder', 'CaseClosed', 'MinutesTaken', 'AnyObjections', 'ItemOne'],
  pike: ['ArmsLength', 'ToThePoint', 'PleaseStandBack', 'RemoteWork', 'Shortlisted', 'KeepDistance'],
};
const HOME = {
  courier: ['LeftNextDoor', 'SignedFor', 'WeMissedYou', 'HandleWithCare', 'SecondClassPost', 'ThisWayUp'],
  debtor: ['Overdue', 'FinalReminder', 'ThirtyDaysNet', 'PleaseRemit', 'InTheRed', 'MinimumPayment'],
  gambler: ['EvenMoney', 'PettyCash', 'DoubleOrQuits', 'OddsAndEnds', 'TailsAgain', 'SafeBet'],
  clerk: ['Notwithstanding', 'SeeAppendixB', 'InTriplicate', 'PursuantTo', 'MutatisMutandis', 'FormElevenC'],
  warden: ['AfterHours', 'NightRate', 'GraveyardShift', 'LightSleeper', 'WhoGoesThere', 'LateLamp'],
  nobody: ['TheUndersigned', 'NameWithheld', 'ToBeConfirmed', 'NotApplicable', 'SomebodyElse', 'BlankField'],
};
/** Whoever is noticed for something may as well be called after it: row, what stands there, handle. The oddest first. */
const NOTICED = [
  ['hat', 'Traffic cone', 'RightOfWay'], ['hat', 'Tea cosy', 'StillSteeping'], ['hat', 'Lampshade', 'FortyWatts'], ['hat', 'Diving helmet', 'OutOfMyDepth'], ['hat', 'Paper crown', 'ActingManager'], ['hat', 'Fur hat', 'DraughtyOffice'], ['hat', 'Welding mask', 'SparksExpected'], ['hat', 'Wreath of wheat', 'GlutenFree'],
  ['horns', 'Halo', 'NoComplaints'], ['horns', 'Broken halo', 'OneComplaint'], ['horns', 'Antlers', 'MindTheDoor'], ['horns', 'Ram', 'HeadFirst'], ['horns', 'Swept back', 'HornsOfDilemma'],
  ['ears', 'Moth feelers', 'LeaveTheLightOn'], ['ears', 'Cat', 'NotTheCat'], ['ears', 'Fins', 'LowTide'], ['ears', 'Goat', 'WillEatPaper'], ['ears', 'Long', 'AllEars'],
  ['wear.eyes', 'Eye patch', 'HalfAnEyeOnIt'], ['wear.eyes', 'Monocle', 'OnReflection'], ['wear.eyes', 'Goggles', 'SafetyFirst'], ['wear.face', 'Straw', 'LunchBreak'], ['wear.face', 'Half mask', 'Anonymised'], ['wear.face', 'Neckerchief', 'NoComment'], ['wear.neck', 'Keys', 'SpareKeys'], ['wear.neck', 'Collar with a bell', 'HardToMiss'],
  ['mark', 'Plaster', 'MinorInjury'], ['mark', 'Stamp', 'Approved'], ['mark', 'Crack', 'HandleBroken'], ['mark', 'Half a face', 'TwoFaced'], ['mark', 'Stitches', 'MendedOnce'],
  ['pupil', 'Star', 'SeeingStars'], ['pupil', 'None', 'BlankStare'], ['beard', 'Long', 'Grandfathered'], ['beard', 'Two plaits', 'SplitDecision'], ['beard', 'Three days', 'LongWeekendOff'],
  ['hair.cut', 'Spikes', 'OwnWeather'], ['hair.cut', 'Shaved', 'LowMaintenance'], ['hair.cut', 'Bun and pencil', 'WhoHasMyPen'], ['hair.cut', 'Tousled', 'FiveMoreMinutes'], ['hair.cut', 'Afro', 'NeedsRoom'], ['hair.cut', 'Long, cut straight', 'MeasuredTwice'], ['hair.cut', 'Long waves', 'SeaView'], ['hair.cut', 'One braid', 'LooseEnds'], ['hair.cut', 'Side part', 'NineOClock'],
  ['frame', 'Giant', 'MindYourHead'], ['frame', 'Small', 'FineDetail'], ['frame', 'Lanky', 'TopShelf'], ['skin', ['Delft', 'Moss', 'Ash', 'Ember', 'Heather', 'Ink'], 'OffColour'],
];
const ANYBODY = ['OutOfOffice', 'AsDiscussed', 'SoftDeadline', 'Unmuted', 'PendingReview', 'KindlyIgnore', 'NoAttachment', 'WhoInvitedMe', 'BackInFive', 'TentativeYes', 'ReadReceipt', 'WrongFloor'];

/** Three of them. `roll` counts how often somebody has asked for others; `more` are those the core knows. */
export function handles(m, roll = 0, more = []) {
  const at = (k) => m.state.picks?.find((p) => p.k === k)?.at;
  const next = (list, i) => list[i % list.length];
  const seen = NOTICED.filter(([k, v]) => [v].flat().includes([m.look[k]].flat()[0])).map((x) => x[2]);
  const any = [...ANYBODY, ...more];
  const out = [next(TRADE[at('discipline')] ?? any, roll), next(HOME[at('origin')] ?? any, roll), seen[roll] ?? next(any, roll - Math.min(roll, seen.length))];
  return [...new Set(out)];
}
