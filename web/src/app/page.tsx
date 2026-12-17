import { Footer } from "@/components/Footer";
import { Header } from "@/components/Header";
import { Closing } from "@/sections/Closing";
import { Control } from "@/sections/Control";
import { HandsFree } from "@/sections/HandsFree";
import { Hero } from "@/sections/Hero";
import { How } from "@/sections/How";
import { Moods } from "@/sections/Moods";
import { OpenSource } from "@/sections/OpenSource";
import { People } from "@/sections/People";
import { Questions } from "@/sections/Questions";
import { Uses } from "@/sections/Uses";
import { WorksWith } from "@/sections/WorksWith";

export default function Page() {
  return (
    <>
      <Header />
      <main id="main">
        <Hero />
        <WorksWith />
        <How />
        <OpenSource />
        <Uses />
        <HandsFree />
        <Moods />
        <People />
        <Control />
        <Questions />
        <Closing />
      </main>
      <Footer />
    </>
  );
}
