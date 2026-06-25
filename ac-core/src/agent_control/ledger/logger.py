# SPDX-License-Identifier: MIT OR Apache-2.0
# Copyright (c) 2026 Emir Ataide

import hashlib
import json
from datetime import datetime
from sqlalchemy import create_engine, Column, String, Integer, Text, DateTime
from sqlalchemy.orm import declarative_base, sessionmaker

Base = declarative_base()

class AuditEntry(Base):
    __tablename__ = 'audit_ledger'

    id = Column(Integer, primary_key=True, autoincrement=True)
    timestamp = Column(DateTime, default=datetime.utcnow)
    command = Column(Text, nullable=False)
    intent_payload = Column(Text, nullable=False) # JSON structure
    risk_level = Column(String(50), nullable=False)
    action_taken = Column(String(50), nullable=False) # ALLOWED, BLOCKED, OVERRIDE
    
    # Cryptographic Chain
    prev_hash = Column(String(64), nullable=False)
    current_hash = Column(String(64), nullable=False)

    def calculate_hash(self):
        """Calculates the SHA256 hash of the current record including the previous hash."""
        payload = f"{self.timestamp}{self.command}{self.intent_payload}{self.risk_level}{self.action_taken}{self.prev_hash}"
        return hashlib.sha256(payload.encode()).hexdigest()

class ForensicLogger:
    def __init__(self, db_path="sqlite:///onefend_audit.db"):
        self.engine = create_engine(db_path, echo=False)
        Base.metadata.create_all(self.engine)
        self.Session = sessionmaker(bind=self.engine)

    def log_event(self, command: str, intent: dict, risk_level: str, action: str):
        session = self.Session()
        try:
            # Get the last hash
            last_entry = session.query(AuditEntry).order_by(AuditEntry.id.desc()).first()
            prev_hash = last_entry.current_hash if last_entry else "0" * 64

            new_entry = AuditEntry(
                command=command,
                intent_payload=json.dumps(intent),
                risk_level=risk_level,
                action_taken=action,
                prev_hash=prev_hash
            )
            
            # Calculate current hash guarantees immutability check
            new_entry.current_hash = new_entry.calculate_hash()

            session.add(new_entry)
            session.commit()
            return new_entry.current_hash
        except Exception as e:
            session.rollback()
            raise e
        finally:
            session.close()

    def verify_integrity(self):
        """Re-calculates hashes to verify the chain hasn't been tampered with."""
        session = self.Session()
        entries = session.query(AuditEntry).order_by(AuditEntry.id.asc()).all()
        
        previous_hash = "0" * 64
        for entry in entries:
            if entry.prev_hash != previous_hash:
                return False, f"Broken link at ID {entry.id}: Prev Hash mismatch"
            
            calculated_hash = entry.calculate_hash()
            if entry.current_hash != calculated_hash:
                return False, f"Tampered record at ID {entry.id}: Hash mismatch"
            
            previous_hash = entry.current_hash
            
        return True, "Ledger Integrity Verified"
