class AuthUserSummary {
  final String id;
  final String employeeCode;
  final String email;
  final String fullName;
  final String role;
  final String jobTitle;
  final String departmentName;
  final String officeName;
  final String? avatarUrl;

  const AuthUserSummary({
    required this.id,
    required this.employeeCode,
    required this.email,
    required this.fullName,
    required this.role,
    required this.jobTitle,
    required this.departmentName,
    required this.officeName,
    this.avatarUrl,
  });

  bool get isManagerOrHr => role == 'manager' || role == 'hr_admin';

  String get initials {
    final parts = fullName.trim().split(RegExp(r'\s+'));
    if (parts.isEmpty) return '?';
    if (parts.length == 1) return parts.first.substring(0, 1).toUpperCase();
    return '${parts.first[0]}${parts.last[0]}'.toUpperCase();
  }

  factory AuthUserSummary.fromJson(Map<String, dynamic> json) {
    return AuthUserSummary(
      id: json['id'] as String,
      employeeCode: json['employee_code'] as String,
      email: json['email'] as String,
      fullName: json['full_name'] as String,
      role: json['role'] as String,
      jobTitle: json['job_title'] as String,
      departmentName: json['department_name'] as String,
      officeName: json['office_name'] as String,
      avatarUrl: json['avatar_url'] as String?,
    );
  }
}
