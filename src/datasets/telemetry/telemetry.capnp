@0x9a4c6e1b2d8f3051;

enum Severity {
    trace @0;
    debug @1;
    info @2;
    warn @3;
    error @4;
    fatal @5;
}

struct Tag {
    key @0 :Text;
    value @1 :Text;
}

struct SpanEvent {
    offsetNs @0 :Int64;
    name @1 :Text;
    dropped @2 :Bool;
    hasMeasurement @3 :Bool;
    measurement @4 :Float64;
}

struct TelemetryRecord {
    traceId @0 :UInt64;
    timestampNs @1 :Int64;
    deltaNs @2 :Int64;
    sequence @3 :UInt32;
    statusCode @4 :Int32;
    severity @5 :Severity;
    sampled @6 :Bool;
    cpuUsage @7 :Float64;
    latencyMs @8 :Float32;
    service @9 :Text;
    message @10 :Text;
    hasErrorDetail @11 :Bool;
    errorDetail @12 :Text;
    hasRetryAfterMs @13 :Bool;
    retryAfterMs @14 :Int64;
    payload @15 :Data;
    tags @16 :List(Tag);
    events @17 :List(SpanEvent);
}

struct TelemetryBatch {
    records @0 :List(TelemetryRecord);
}
