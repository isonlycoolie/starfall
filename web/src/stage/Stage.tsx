"use client";
import { useEffect, useState, type ReactNode, type RefObject } from "react";
import { Icon } from "@/components/Icon";
import type { AppName } from "@/windows/AppIcon";
import { Companion } from "./Companion";
import { HEIGHT, WIDTH, type Desk, type Point } from "./desk";
import { Pointer } from "./Pointer";
import { Icons, Taskbar } from "./Taskbar";
import styles from "./stage.module.css";

type Props = {
  view: RefObject<HTMLDivElement | null>;
  state: Desk;
  playing: boolean;
  toggle: () => void;
  app: AppName;
  /** The colour of the card the screen sits in. Without one, the screen stands alone. */
  mat?: "sky" | "coral" | "sun" | "orchid" | "lime" | "mint" | "rose";
  /** What the scene shows, for those who cannot see it. */
  label: string;
  /** Where a narrow screen looks. Follows the pointer when left out. */
  focus?: Point;
  /** How close a narrow screen looks. */
  close?: number;
  /** starfall's own window. While it is open the small one is away. */
  home?: ReactNode;
  /** Whether that window is open. */
  atHome?: boolean;
  children: ReactNode;
};

const NARROW = 640;
const BAR = 48;
/** The small window stands in the middle, this far above the taskbar, as the app puts it. */
const ABOVE = 18;

/** Never shows what lies beyond the screen. */
const pan = (from: number, most: number) => -Math.min(Math.max(from, 0), Math.max(most, 0));

