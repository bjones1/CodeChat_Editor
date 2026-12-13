// The CodeChat Editor, a word processor for software developers.<br>Copyright
// (C) 2024-2026 Bryan A. Jones.
//
// This file is part of the CodeChat Editor. The CodeChat Editor is free
// software: you can redistribute it and/or modify it under the terms of the GNU
// General Public License as published by the Free Software Foundation, either
// version 3 of the License, or (at your option) any later version of the GNU
// General Public License.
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
// `capture-activity.ts` -- Track file focus and documentation episodes
// ====================================================================
//
// Observations contain only values captured in the editor callback. The
// extension serializes the resulting effects after this transition completes.

export type CaptureActivityKind = "doc" | "code" | "other";

export interface CaptureDocSegment {
    startedAtMs: number;
    filePath: string;
    languageId?: string;
    episodeId: string;
    segmentIndex: number;
}

export interface CaptureActivityState {
    activityKind: CaptureActivityKind;
    focusedFilePath?: string;
    focusedFileKey?: string;
    editorGroupId?: number;
    docSegment?: CaptureDocSegment;
}

export interface CaptureActivityObservation {
    nowMs: number;
    kind: CaptureActivityKind;
    filePath?: string;
    fileKey?: string;
    editorGroupId?: number;
    languageId?: string;
    focusReason?: string;
}

export type CaptureActivityEffect =
    | {
          type: "file_focus_changed";
          filePath?: string;
          from: CaptureActivityKind;
          to: CaptureActivityKind;
          reason: string;
          editorGroupId?: number;
          previousEditorGroupId?: number;
          fileChanged: boolean;
          editorGroupChanged: boolean;
      }
    | {
          type: "switch_pane";
          filePath?: string;
          from: "doc" | "code";
          to: "doc" | "code";
      }
    | {
          type: "doc_session_started";
          filePath: string;
          episodeId: string;
          segmentIndex: number;
          startedBy: string;
      }
    | {
          type: "doc_session_ended";
          filePath: string;
          episodeId: string;
          segmentIndex: number;
          languageId?: string;
          durationMs: number;
          closedBy: string;
      };

export interface CaptureActivityTransition {
    state: CaptureActivityState;
    effects: CaptureActivityEffect[];
}

export function createCaptureActivityState(): CaptureActivityState {
    return { activityKind: "other" };
}

function isDocOrCode(kind: CaptureActivityKind): kind is "doc" | "code" {
    return kind === "doc" || kind === "code";
}

function endDocSegment(
    // The original file owns the duration even after it closes.
    segment: CaptureDocSegment,
    // Time of the event ending this interval.
    nowMs: number,
    // Cause recorded with the duration and end event.
    closedBy: string,
    // Metadata for both closing rows.
): CaptureActivityEffect {
    return {
        type: "doc_session_ended",
        filePath: segment.filePath,
        languageId: segment.languageId,
        episodeId: segment.episodeId,
        segmentIndex: segment.segmentIndex,
        durationMs: Math.max(0, nowMs - segment.startedAtMs),
        closedBy,
    };
}

export function transitionCaptureActivity(
    // Previous focus and any documentation segment in progress.
    state: CaptureActivityState,
    // A focus, column, selection or edit callback from the active editor.
    observation: CaptureActivityObservation,
    // Allocate one opaque identifier per continuous documentation episode.
    createEpisodeId: () => string,
    // The updated context and the ordered rows to deliver.
): CaptureActivityTransition {
    const effects: CaptureActivityEffect[] = [];
    const fileChanged =
        state.focusedFileKey !== observation.fileKey ||
        (state.focusedFilePath === undefined) !==
            (observation.filePath === undefined);
    const editorGroupChanged =
        state.editorGroupId !== observation.editorGroupId;
    const focusContextChanged = fileChanged || editorGroupChanged;

    let continuedEpisode:
        { episodeId: string; segmentIndex: number } | undefined;
    let docSegment = state.docSegment;
    if (
        docSegment !== undefined &&
        (observation.kind !== "doc" || fileChanged)
    ) {
        const closedBy = fileChanged
            ? "file_focus_changed"
            : observation.kind === "code"
              ? "switch_to_code"
              : "activity_change";
        effects.push(endDocSegment(docSegment, observation.nowMs, closedBy));
        if (
            fileChanged &&
            state.activityKind === "doc" &&
            observation.kind === "doc"
        ) {
            continuedEpisode = {
                episodeId: docSegment.episodeId,
                segmentIndex: docSegment.segmentIndex + 1,
            };
        }
        docSegment = undefined;
    }

    if (focusContextChanged) {
        effects.push({
            type: "file_focus_changed",
            filePath: observation.filePath,
            from: state.activityKind,
            to: observation.kind,
            reason: observation.focusReason ?? "active_editor_changed",
            editorGroupId: observation.editorGroupId,
            previousEditorGroupId: state.editorGroupId,
            fileChanged,
            editorGroupChanged,
        });
    }

    if (
        isDocOrCode(state.activityKind) &&
        isDocOrCode(observation.kind) &&
        observation.kind !== state.activityKind
    ) {
        effects.push({
            type: "switch_pane",
            filePath: observation.filePath,
            from: state.activityKind,
            to: observation.kind,
        });
    }

    if (
        observation.kind === "doc" &&
        docSegment === undefined &&
        observation.filePath !== undefined &&
        observation.fileKey !== undefined
    ) {
        const episode = continuedEpisode ?? {
            episodeId: createEpisodeId(),
            segmentIndex: 0,
        };
        docSegment = {
            startedAtMs: observation.nowMs,
            filePath: observation.filePath,
            languageId: observation.languageId,
            episodeId: episode.episodeId,
            segmentIndex: episode.segmentIndex,
        };
        effects.push({
            type: "doc_session_started",
            filePath: observation.filePath,
            episodeId: episode.episodeId,
            segmentIndex: episode.segmentIndex,
            startedBy: fileChanged ? "file_focus_changed" : "activity_change",
        });
    }

    return {
        state: {
            activityKind: observation.kind,
            focusedFilePath: observation.filePath,
            focusedFileKey: observation.fileKey,
            editorGroupId: observation.editorGroupId,
            docSegment,
        },
        effects,
    };
}

export function stopCaptureActivity(
    // State at shutdown.
    state: CaptureActivityState,
    // Shutdown time before any pending deliveries finish.
    nowMs: number,
    // Reason for closing the recording.
    closedBy: string,
    // Final segment, if any, and empty state for the next recording.
): CaptureActivityTransition {
    const effects =
        state.docSegment === undefined
            ? []
            : [endDocSegment(state.docSegment, nowMs, closedBy)];
    return {
        state: createCaptureActivityState(),
        effects,
    };
}
