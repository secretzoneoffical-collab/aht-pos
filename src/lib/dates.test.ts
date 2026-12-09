import { describe, expect, it } from "vitest";
import { rangeOf, today } from "@/lib/dates";

describe("rangeOf", () => {
  it("follows the Algerian week and calendar months", () => {
    expect(rangeOf("this_week", "2026-09-30")).toEqual({ from: "2026-09-27", to: "2026-09-30" });
    expect(rangeOf("last_week", "2026-09-30")).toEqual({ from: "2026-09-20", to: "2026-09-26" });
    expect(rangeOf("last_month", "2026-03-31")).toEqual({ from: "2026-02-01", to: "2026-02-28" });
    expect(rangeOf("this_year", "2026-09-30")).toEqual({ from: "2026-01-01", to: "2026-09-30" });
  });
});

describe("country business dates", () => {
  it("uses Cairo's seasonal clock while keeping Algeria at UTC+1", () => {
    const lateEvening = Date.UTC(2026, 5, 1, 22, 30);
    expect(today(lateEvening, "EG")).toBe("2026-06-02");
    expect(today(lateEvening, "DZ")).toBe("2026-06-01");
    expect(today(lateEvening, "EG")).toBe("2026-06-02");
    expect(today(Date.UTC(2026, 0, 1, 22, 30), "EG")).toBe("2026-01-02");
    expect(today(Date.UTC(2026, 0, 1, 22, 30), "DZ")).toBe("2026-01-01");
  });

  it("changes Cairo's offset at the 2026 daylight-saving boundaries", () => {
    expect(today(Date.UTC(2026, 3, 23, 21, 30), "EG")).toBe("2026-04-23");
    expect(today(Date.UTC(2026, 3, 23, 22, 30), "EG")).toBe("2026-04-24");
    expect(today(Date.UTC(2026, 9, 29, 20, 30), "EG")).toBe("2026-10-29");
    expect(today(Date.UTC(2026, 9, 29, 21, 30), "EG")).toBe("2026-10-29");
  });
});
