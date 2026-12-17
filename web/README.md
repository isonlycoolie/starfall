# starfall on the web

The landing page. Next.js, exported as plain files, with nothing at runtime besides React and [Lenis](https://github.com/darkroomengineering/lenis) for the scrolling.

```
pnpm install
pnpm dev        # http://localhost:3130
pnpm build      # writes out/
```

| Folder | What is in it |
|---|---|
| `src/content` | Every word and link, and the facts compared with Skydive (check them again before publishing). `downloads` has no addresses until the files are public |
| `src/sections` | The page, top to bottom |
| `src/stage` | The Windows screen, the pointer with its falling star, and the companion |
| `src/windows` | Chrome, Gmail, Booking.com, GitHub, Excel, Word, Settings, File Explorer and starfall's own window, drawn in code |
| `src/scenes` | What happens in each example, step by step |
| `src/art` | The drawings on the cards |

Set `NEXT_PUBLIC_SITE_URL` when building for a real address.

## Not ours

- The wallpaper is [a photo by Olivier Russo](https://commons.wikimedia.org/wiki/File:When_the_sunrise_the_light_is_magic_!_(Unsplash).jpg), CC0.
- The hotel photos and the portrait are from StockSnap, CC0: [1](https://stocksnap.io/photo/hotel-room-DGBAEIS339), [2](https://stocksnap.io/photo/modern-room-ORRHZ1VULX), [3](https://stocksnap.io/photo/hotel-bed-XVTMPEYKEE), [4](https://stocksnap.io/photo/bedroom-clean-OE0F9BHXJQ), [5](https://stocksnap.io/photo/pool-resort-GFB7BAKJV5), [the portrait](https://stocksnap.io/photo/smiling-woman-W6GFOSFAXA).
- The photos in "Use your computer without touching it" are from Pexels, under the [Pexels licence](https://www.pexels.com/license/): [prosthetic arms](https://www.pexels.com/photo/engineer-fitting-prosthetic-arm-3912950/), [wheelchair](https://www.pexels.com/photo/serious-woman-in-wheelchair-working-on-laptop-in-cafe-6980176/), [hands](https://www.pexels.com/photo/elderly-person-during-drawing-therapy-4566528/), [laptop](https://www.pexels.com/photo/elderly-woman-sitting-using-a-laptop-8124179/).
- The sky in the open source section is [a photo from rawpixel](https://www.rawpixel.com/image/5974241/free-public-domain-cc0-photo), CC0. The small icons in the GitHub window are Octicons, MIT.
- The Skydive mark is cut from [a picture on OpenAI’s own page](https://openai.com/index/meet-skydive/). It belongs to OpenAI and only names their product in the comparison.
- The icons inside Gmail, Booking.com and Chrome are Material Symbols, Apache 2.0.
- The logos of Google, Gmail, Chrome, Booking.com and the Microsoft apps belong to their owners. The footer says so.
- The people, emails and figures in the examples are made up.
