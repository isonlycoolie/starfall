export type Hotel = { name: string; photo: string; stars: number; place: string; far: string; room: string; beds: string; breakfast: boolean; deal?: string; score: string; word: string; reviews: string; total: number };

/** Made-up hotels. The photos are from StockSnap, CC0. */
export const hotels: Hotel[] = [
  { name: "The Tiled Courtyard", photo: "room-2", stars: 3, place: "Graça, Lisbon", far: "1.4 km from centre", room: "Small Double Room", beds: "1 double bed", breakfast: false, score: "8.4", word: "Very good", reviews: "963 reviews", total: 196 },
  { name: "Hotel Marévia", photo: "bed-4", stars: 4, place: "Baixa, Lisbon", far: "300 m from centre", room: "Superior Double Room", beds: "1 extra-large double bed", breakfast: true, score: "8.9", word: "Excellent", reviews: "2,117 reviews", total: 356 },
  { name: "Casa Azulina", photo: "room-3", stars: 4, place: "Alfama, Lisbon", far: "900 m from centre", room: "Double Room with Balcony", beds: "1 large double bed", breakfast: true, deal: "Early 2027 Deal", score: "9.2", word: "Superb", reviews: "1,384 reviews", total: 248 },
  { name: "Quinta da Ventura", photo: "pool", stars: 4, place: "Belém, Lisbon", far: "5.2 km from centre", room: "Twin Room with Pool View", beds: "2 single beds", breakfast: true, score: "8.7", word: "Excellent", reviews: "748 reviews", total: 290 },
];

/** The one it picks. */
export const best = hotels[2];
