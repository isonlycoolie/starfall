"use client";
import { startTransition, useCallback, useEffect, useState } from "react";
import { AcrossScene } from "@/scenes/AcrossScene";
import { ExcelScene } from "@/scenes/ExcelScene";
import { FilesScene } from "@/scenes/FilesScene";
import { HotelScene } from "@/scenes/HotelScene";
import { MailScene } from "@/scenes/MailScene";
import { SettingsScene } from "@/scenes/SettingsScene";
import { WordScene } from "@/scenes/WordScene";
import styles from "./uses.module.css";

const uses = [
  { id: "use-mail", title: "Reply to an email", text: "Say it in a sentence. It drafts, and asks before sending.", Scene: MailScene },
  { id: "use-excel", title: "Build a budget", text: "It enters the figures, writes the formulas and adds them up.", Scene: ExcelScene },
  { id: "use-across", title: "Work across apps", text: "It reads the invoice in Gmail and fills in your spreadsheet.", Scene: AcrossScene },
  { id: "use-word", title: "Draft a document", text: "A Word document with proper headings, ready for you to edit.", Scene: WordScene },
  { id: "use-web", title: "Compare hotels", text: "It compares the results and recommends one, with the price.", Scene: HotelScene },
  { id: "use-settings", title: "Change a setting", text: "Ask for the result. It finds the right page in Windows.", Scene: SettingsScene },
  { id: "use-files", title: "Organize a folder", text: "Describe the order you want. It asks before deleting.", Scene: FilesScene },
];

