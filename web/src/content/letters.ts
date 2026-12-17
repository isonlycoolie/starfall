export type Letter = {
  from: string;
  address: string;
  subject: string;
  text: string;
  time: string;
  colour: string;
  unread?: boolean;
  starred?: boolean;
  /** What it says, for the ones that are opened. */
  body?: string;
};

/** The inbox every mail example opens. All of it is made up. */
export const letters: Letter[] = [
  {
    from: "Maya Lindqvist",
    address: "maya@example.com",
    subject: "Friday dinner, new time",
    text: "The table on Friday is now at 7:30, not 7:00. Same place, Casa da Praia",
    time: "9:38 AM",
    colour: "#b8527a",
    unread: true,
    body: "Hi Ada,\n\nThe table on Friday is now at 7:30, not 7:00. Same place, Casa da Praia, by the river.\n\nCould you let Jonas know? I don’t have his new address.\n\nSee you there,\nMaya",
  },
  {
    from: "Ines Duarte",
    address: "ines@example.com",
    subject: "Lunch on Thursday?",
    text: "Are we still on for lunch? I could book the new place on the square",
    time: "9:12 AM",
    colour: "#6a5acd",
    unread: true,
    body: "Hi Ada,\n\nAre we still on for lunch on Thursday? I could book the new place on the square. They do the grilled fish you like.\n\nInes",
  },
  {
    from: "Bright Plumbing",
    address: "office@brightplumbing.example",
    subject: "Invoice 1182 for your kitchen tap",
    text: "Thank you for having us. The total is $180.00, due on 31 December",
    time: "8:57 AM",
    colour: "#1a73e8",
    unread: true,
    body: "Hello Ada,\n\nThank you for having us on Tuesday. Here is the invoice for the kitchen tap.\n\nTotal: $180.00\nDue: 31 December 2026\n\nKind regards,\nBright Plumbing",
  },
  { from: "City Library", address: "hello@library.example", subject: "Your book is ready", text: "Pick it up at the front desk within seven days. Bring your card", time: "8:30 AM", colour: "#3a7ca5" },
  { from: "Nils, me 3", address: "nils@example.com", subject: "Photos from Saturday", text: "I put them all in the shared folder. The one of the dog is the best", time: "Dec 16", colour: "#7d9b3d", starred: true },
  { from: "Priya Nair", address: "priya@example.com", subject: "Draft agenda for Monday", text: "Two points left to fill in. Could you add yours before the weekend?", time: "Dec 16", colour: "#c0562f", unread: true },
  { from: "Harbour Dental", address: "care@harbourdental.example", subject: "See you in January", text: "Your next visit is on 14 January at 10:15. Reply to move it", time: "Dec 16", colour: "#2f8f83" },
  { from: "Atlas Rail", address: "tickets@atlasrail.example", subject: "Your winter timetable", text: "New morning trains between Lisbon and Porto from 13 December", time: "Dec 15", colour: "#0b5d4b" },
  { from: "Tomás, Lena 5", address: "tomas@example.com", subject: "Re: Keys for the cabin", text: "Lena has the spare set. I can bring mine on Thursday if that’s easier", time: "Dec 15", colour: "#a8632e", starred: true },
  { from: "Book Club", address: "club@example.com", subject: "January is your pick", text: "Send us three titles and we’ll vote on Sunday", time: "Dec 14", colour: "#8e4ec6" },
  { from: "Green Grocer", address: "orders@greengrocer.example", subject: "Your order is on its way", text: "Arriving today between 5 and 7 PM. Nothing was swapped", time: "Dec 14", colour: "#3c8c40" },
  { from: "Omar Haddad", address: "omar@example.com", subject: "The recipe you asked for", text: "Don’t skip the lemon. And let it rest for ten minutes before you cut it", time: "Dec 13", colour: "#b3261e" },
  { from: "Swim School", address: "team@swimschool.example", subject: "Spring lessons are open", text: "Last year’s families can sign up first, until 20 December", time: "Dec 12", colour: "#0277bd" },
];
