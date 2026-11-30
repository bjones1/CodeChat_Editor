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
// `debug_enabled.mts` -- Configure debug features
// ===============================================
//
// True enables additional debug logging. See <xref ref="cc-ZenK8Yexj7"></xref>,
// <xref ref="cc-ZenK8Yexj8"></xref>.
declare global {
    const DEBUG_ENABLED: boolean;
}

// The max length of a message to show in the console when debug logging is
// enabled.
export const MAX_MESSAGE_LENGTH = 50000;

/*eslint-disable-next-line @typescript-eslint/no-explicit-any */
export const consoleLog = (...args: any) => {
    if (DEBUG_ENABLED) {
        console.log(...args);
    }
};
