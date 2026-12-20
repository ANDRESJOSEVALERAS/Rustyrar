import { useRef } from "react";
import gsap from "gsap";
import { useGSAP } from "@gsap/react";
import { AlertCircle, CheckCircle2, X } from "lucide-react";
import { Button } from "@/components/ui/button";
import { Progress } from "@/components/ui/primitives";
import { formatBytes, formatElapsed, formatSpeed } from "@/lib/format";
import type { JobFinishedPayload, ProgressEvent } from "@/types/archive";

gsap.registerPlugin(useGSAP);

interface OperationCenterProps {
  activeJobId: number | null;
  progress: ProgressEvent | null;
  lastOutcome: JobFinishedPayload | null;
  onCancel: (jobId: number) => void;
  onDismissOutcome: () => void;
}

export function OperationCenter({
  activeJobId,
  progress,
  lastOutcome,
  onCancel,
  onDismissOutcome,
}: OperationCenterProps) {
  const cardRef = useRef<HTMLDivElement>(null);
  const visible = activeJobId !== null || lastOutcome !== null;

  useGSAP(
    () => {
      if (!visible || !cardRef.current) return;
      const mm = gsap.matchMedia();
      mm.add("(prefers-reduced-motion: no-preference)", () => {
        gsap.fromTo(
          cardRef.current,
          { y: 12, autoAlpha: 0 },
          { y: 0, autoAlpha: 1, duration: 0.18, ease: "power2.out", clearProps: "transform" },
        );
      });
      return () => mm.revert();
    },
    { scope: cardRef, dependencies: [activeJobId !== null, lastOutcome !== null] },
  );

  if (!visible) return null;

  const isRunning = activeJobId !== null;
  const opLabel =
    progress?.operation === "create"
      ? "Creating archive"
      : progress?.operation === "test"
        ? "Testing integrity"
        : "Extracting archive";

  return (
    <div
      ref={cardRef}
      role="status"
      aria-live="polite"
      className="fixed right-4 bottom-9 w-[380px] max-w-[calc(100vw-32px)] rounded-[var(--rr-r-12)] bg-[var(--rr-overlay)] p-3.5 shadow-[var(--rr-elev-float)]"
    >
      {isRunning ? (
        <div className="flex flex-col gap-2.5">
          <div className="flex items-center justify-between gap-2">
            <div className="flex min-w-0 flex-col">
              <span className="text-[13px] font-semibold text-foreground">{opLabel}</span>
              <span className="truncate font-mono text-[11px] text-[var(--rr-text-subtle)]">
                {progress?.currentFile || "Scanning entries…"}
              </span>
            </div>
            <Button
              variant="outline"
              size="sm"
              onClick={() => activeJobId !== null && onCancel(activeJobId)}
            >
              Cancel
            </Button>
          </div>

          <Progress value={progress?.percent ?? 0} />

          <div className="flex items-center justify-between text-[12px] tabular-nums text-[var(--rr-text-muted)]">
            <span>
              {progress
                ? `${progress.filesDone}/${progress.filesTotal || "?"} files (${formatBytes(progress.bytesDone)})`
                : "Starting…"}
            </span>
            <span>
              {progress
                ? `${formatSpeed(progress.speedMbS)} · ${formatElapsed(progress.elapsedMs)}`
                : "0.0s"}
            </span>
          </div>
        </div>
      ) : lastOutcome ? (
        <div className="flex items-start justify-between gap-3">
          <div className="flex min-w-0 items-start gap-2.5">
            {lastOutcome.ok ? (
              <CheckCircle2 className="mt-0.5 size-4 shrink-0 text-[var(--rr-synced)]" />
            ) : (
              <AlertCircle className="mt-0.5 size-4 shrink-0 text-[var(--rr-danger)]" />
            )}
            <div className="flex min-w-0 flex-col gap-0.5">
              <span className="text-[13px] font-semibold text-foreground">
                {lastOutcome.ok
                  ? lastOutcome.testSummary
                    ? `Verified ${lastOutcome.testSummary.filesTested} files`
                    : `Completed (${lastOutcome.summary?.filesProcessed ?? 0} files)`
                  : lastOutcome.cancelled
                    ? "Operation cancelled"
                    : "Operation failed"}
              </span>
              <span className="break-words text-[12px] text-[var(--rr-text-muted)]">
                {lastOutcome.ok && lastOutcome.summary
                  ? `${formatBytes(lastOutcome.summary.bytesProcessed)} at ${formatSpeed(lastOutcome.summary.averageSpeedMbS)} in ${formatElapsed(lastOutcome.summary.elapsedMs)}`
                  : lastOutcome.ok && lastOutcome.testSummary
                    ? `${formatBytes(lastOutcome.testSummary.bytesVerified)} checked in ${formatElapsed(lastOutcome.testSummary.elapsedMs)}`
                    : lastOutcome.error}
              </span>
            </div>
          </div>
          <Button
            variant="ghost"
            size="icon-xs"
            onClick={onDismissOutcome}
            aria-label="Dismiss notification"
          >
            <X />
          </Button>
        </div>
      ) : null}
    </div>
  );
}
