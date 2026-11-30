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
// `showToast.mts` -- Show a toast message
// =============================================================================
import Toastify from "toastify-js";
import "toastify-js/src/toastify.css";

// A `duration` which shows a toast until the user dismisses it; see the
// [Toastify API](https://github.com/apvarun/toastify-js#api).
export const TOAST_NO_TIMEOUT = -1;

export const showToast = (
    // The message to show.
    text: string,
    // How long to show the toast, in ms, or `TOAST_NO_TIMEOUT`.
    duration = 20000,
) =>
    Toastify({
        text,
        duration,
        newWindow: true,
        close: true,
        escapeMarkup: true,
        gravity: "top",
        position: "right",
        stopOnFocus: true,
        style: {
            background: "linear-gradient(to right, #b00049ff, #e76d8bff)",
            zIndex: "10000",
        },
    }).showToast();
