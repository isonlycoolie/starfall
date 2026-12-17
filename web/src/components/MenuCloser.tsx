"use client";
import { useEffect } from "react";

/** A link in the menu leads to a place on the same page, so the menu has to get out of the way by itself. */
export function MenuCloser() {
  useEffect(() => {
    const menu = document.getElementById("menu");
    const close = (e: Event) => (e.target as Element).closest("a") && menu?.hidePopover();
    menu?.addEventListener("click", close);
    return () => menu?.removeEventListener("click", close);
  }, []);
  return null;
}
