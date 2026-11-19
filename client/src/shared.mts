// The CodeChat Editor, a word processor for software developers.<br>Copyright
// (C) 2024-2026 Bryan A. Jones.
//
// This file is part of the CodeChat Editor. The CodeChat Editor is free
// software: you can redistribute it and/or modify it under the terms of the GNU
// General Public License as published by the Free Software Foundation, either
// version 3 of the License, or (at your option) any later version.
//
// The CodeChat Editor is distributed in the hope that it will be useful, but
// WITHOUT ANY WARRANTY; without even the implied warranty of MERCHANTABILITY or
// FITNESS FOR A PARTICULAR PURPOSE. See the GNU General Public License for more
// details.
//
// You should have received a copy of the GNU General Public License along with
// the CodeChat Editor. If not, see
// [http://www.gnu.org/licenses](http://www.gnu.org/licenses).
//
// `shared.mts` -- Shared definitions
// ==================================
//
// The time, in ms, to wait between the last user edit and sending updated data
// to the Server.
export const autoUpdateTimeoutMs = 300;

// Produce a whole random number. Fractional numbers aren't consistently
// converted to the same number across JavaScript and Rust. Note that the
// mantissa of a JavaScript `Number` is 53 bits per the
// [docs](https://developer.mozilla.org/en-US/docs/Web/JavaScript/Reference/Global_Objects/Number#number_encoding).
// To be certain, also floor the result.
export const rand = () => Math.floor(Math.random() * 2 ** 53);

// Extract a user-facing message from a thrown value or a promise's rejection
// reason. A simple `error instanceof Error` fails for errors created in another
// realm -- for example, those thrown in the Client's iframe then caught by the
// Framework. Better would be
// [Error.isError()](https://developer.mozilla.org/en-US/docs/Web/JavaScript/Reference/Global_Objects/Error/isError),
// but this needs newer browser support than this project targets.
export const getErrorMessage = (
    // The thrown value or rejection reason.
    error: unknown,
    // The error's message, or a generic message if `error` provides none.
): string => {
    const message = (error as { message?: unknown } | null | undefined)
        ?.message;
    if (typeof message === "string") {
        // Extracts the text from `throw new Error('Your text')`.
        return message;
    }
    if (typeof error === "string") {
        // Extracts the text from `throw 'Your text'`.
        return error;
    }
    return "An unexpected error occurred. Please try again.";
};

// ### Message types
//
// These mirror the same definitions in the Rust webserver, so that the two can
// exchange messages. All these files are build by running `cargo test
// export_bindings`.
import { EditorMessageContents } from "./rust-types/EditorMessageContents.js";
import { EditorMessage } from "./rust-types/EditorMessage.js";
import { CodeChatForWeb } from "./rust-types/CodeChatForWeb.js";
import { CodeMirrorDiffable } from "./rust-types/CodeMirrorDiffable.js";
import { CodeMirror } from "./rust-types/CodeMirror.js";
import { StringDiff } from "./rust-types/StringDiff.js";
import { CodeMirrorDocBlockTuple } from "./rust-types/CodeMirrorDocBlockTuple.js";
import { UpdateMessageContents } from "./rust-types/UpdateMessageContents.js";
import { ResultOkTypes } from "./rust-types/ResultOkTypes.js";
import { ResultErrTypes } from "./rust-types/ResultErrTypes.js";
import { CaptureEventWire } from "./rust-types/CaptureEventWire.js";
import { CaptureStatus } from "./rust-types/CaptureStatus.js";

// Manually define this, since `ts-rs` can't export `webserver.MessageResult`.
type MessageResult = { Ok: ResultOkTypes } | { Err: ResultErrTypes };

// Modified from [SO](https://stackoverflow.com/a/79050131). If the value is a
// string, use it; otherwise, assume it's a dict and use its key.
type KeysOfRustEnum<T> = T extends T ? (T extends string ? T : keyof T) : never;

export type {
    CodeMirror,
    CodeMirrorDiffable,
    CodeMirrorDocBlockTuple,
    CaptureEventWire,
    CaptureStatus,
    CodeChatForWeb,
    EditorMessage,
    EditorMessageContents,
    KeysOfRustEnum,
    MessageResult,
    StringDiff,
    UpdateMessageContents,
};
