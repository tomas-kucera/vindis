export type LicenceErrorCode = "NotAKey" | "NotWhole" | "Wrong" | "Newer" | "Refused";
export type ListErrorCode = "NotAList" | "Wrong" | "Newer";

const LICENCE: Record<LicenceErrorCode, string> = {
  NotAKey: "This is not a licence key of this product.",
  NotWhole: "A part of the key is missing. Copy all of it, up to its last line.",
  Wrong: "The key is not right: something in it was changed. Copy it again.",
  Newer: "This key needs a newer version.",
  Refused: "This licence is no longer valid.",
};

const LIST: Record<ListErrorCode, string> = {
  NotAList: "This is not a list of revoked licences.",
  Wrong: "The list of revoked licences is not right.",
  Newer: "The list of revoked licences needs a newer version.",
};

/** Why a key is not accepted. The message is one to show. */
export class LicenceError extends Error {
  override name = "LicenceError";
  constructor(readonly code: LicenceErrorCode) {
    super(LICENCE[code]);
  }
}

/** Why a list of revoked licences is not taken. The message is one to show. */
export class ListError extends Error {
  override name = "ListError";
  constructor(readonly code: ListErrorCode) {
    super(LIST[code]);
  }
}
